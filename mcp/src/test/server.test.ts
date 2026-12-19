import assert from 'node:assert/strict';
import { test } from 'node:test';

import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';

import { TailharkClient } from '../client.js';
import { createServer } from '../server.js';

const respond = (body: unknown, status = 200) =>
    new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });

/** Connects a client to the server with the API answered by `handler`. */
async function connect(handler: (url: URL, init?: RequestInit) => Response) {
    const calls: URL[] = [];
    const fake = (async (input: string | URL | Request, init?: RequestInit) => {
        const url = new URL(input instanceof Request ? input.url : input.toString());
        calls.push(url);
        return handler(url, init);
    }) as typeof fetch;

    const [clientSide, serverSide] = InMemoryTransport.createLinkedPair();
    await createServer(new TailharkClient('https://tailhark.test/', 'thp_secret', fake)).connect(serverSide);
    const client = new Client({ name: 'test', version: '0' });
    await client.connect(clientSide);

    return { client, calls };
}

const textOf = (result: unknown) => (result as { content: { text: string }[] }).content[0].text;

void test('it exposes five read-only tools', async () => {
    const { client } = await connect(() => respond({}));
    const { tools } = await client.listTools();

    assert.deepEqual(tools.map((tool) => tool.name).sort(), [
        'get_account_usage',
        'get_project_health',
        'list_projects',
        'list_recent_alerts',
        'search_logs',
    ]);
    assert.ok(tools.every((tool) => tool.annotations?.readOnlyHint === true));
});

void test('list_projects sends the token and summarises each project', async () => {
    let authorization: string | null = null;
    const { client, calls } = await connect((_url, init) => {
        authorization = new Headers(init?.headers).get('Authorization');
        return respond({
            data: [
                {
                    name: 'Billing',
                    slug: 'billing-api',
                    environment: 'production',
                    is_active: true,
                    logs_24h: 120,
                    errors_24h: 7,
                },
            ],
        });
    });

    const result = await client.callTool({ name: 'list_projects', arguments: {} });

    assert.equal(authorization, 'Bearer thp_secret');
    assert.equal(calls[0].toString(), 'https://tailhark.test/api/v1/projects');
    assert.match(textOf(result), /billing-api \(production\): 120 logs, 7 errors in 24h/);
});

void test('search_logs forwards the filters and prints context', async () => {
    const { client, calls } = await connect(() =>
        respond({
            data: [
                {
                    project: 'billing-api',
                    level: 'error',
                    message: 'Card declined',
                    context: { order: 42 },
                    occurred_at: '2026-12-21T10:00:00Z',
                },
            ],
        }),
    );

    const result = await client.callTool({
        name: 'search_logs',
        arguments: { project: 'billing-api', level: 'error,critical', query: 'declined', minutes: 60, limit: 5 },
    });

    const sent = calls[0].searchParams;
    assert.equal(sent.get('project'), 'billing-api');
    assert.equal(sent.get('level'), 'error,critical');
    assert.equal(sent.get('q'), 'declined');
    assert.equal(sent.get('minutes'), '60');
    assert.equal(sent.get('limit'), '5');
    assert.match(textOf(result), /\[error\] billing-api: Card declined\n {4}context: {"order":42}/);
});

void test('long contexts are truncated so they do not flood the model', async () => {
    const { client } = await connect(() =>
        respond({
            data: [
                { project: 'p', level: 'info', message: 'big', context: { blob: 'x'.repeat(5000) }, occurred_at: 't' },
            ],
        }),
    );

    const text = textOf(await client.callTool({ name: 'search_logs', arguments: {} }));

    assert.ok(text.length < 1000);
    assert.match(text, /truncated/);
});

void test('get_project_health summarises levels and top errors', async () => {
    const { client } = await connect(() =>
        respond({
            hours: 6,
            logs: 50,
            errors: 9,
            by_level: { info: 40, warning: 1, error: 8, critical: 1 },
            top_errors: [{ message: 'timeout on /pay', count: 6 }],
            alerts_fired: 2,
        }),
    );

    const text = textOf(
        await client.callTool({ name: 'get_project_health', arguments: { project: 'billing-api', hours: 6 } }),
    );

    assert.match(text, /Last 6h · billing-api/);
    assert.match(text, /9 errors; 2 alerts fired/);
    assert.match(text, /6× timeout on \/pay/);
});

void test('API errors come back as readable tool errors', async () => {
    const { client } = await connect(() =>
        respond({ error: 'unauthorized', message: 'Invalid or missing API token' }, 401),
    );

    const result = await client.callTool({ name: 'list_projects', arguments: {} });

    assert.equal(result.isError, true);
    assert.match(textOf(result), /Invalid or missing API token\. Check TAILHARK_TOKEN/);
});

void test('an unknown project is reported, not thrown', async () => {
    const { client } = await connect(() =>
        respond({ error: 'not_found', message: 'No project with slug "nope"' }, 404),
    );

    const result = await client.callTool({ name: 'get_project_health', arguments: { project: 'nope' } });

    assert.equal(result.isError, true);
    assert.match(textOf(result), /No project with slug "nope"/);
});

void test('invalid arguments are rejected before reaching the API', async () => {
    const { client, calls } = await connect(() => respond({}));

    const result = await client.callTool({ name: 'search_logs', arguments: { limit: 5000 } }).catch((error) => error);

    assert.equal(calls.length, 0);
    assert.ok(result instanceof Error || (result as { isError?: boolean }).isError);
});
