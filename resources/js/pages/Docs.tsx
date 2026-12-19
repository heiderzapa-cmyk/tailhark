import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { CodeBlock, CodeTabs } from '@/components/code-block';
import { SiteFooter, SiteHeader } from '@/components/site-header';
import { Badge } from '@/components/ui/badge';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { ThemeProvider } from '@/lib/theme';
import { formatNumber } from '@/lib/format';
import type { Plan } from '@/types';

const SECTIONS = [
    ['quickstart', 'Quickstart'],
    ['authentication', 'Authentication'],
    ['ingest', 'Send logs'],
    ['laravel', 'Laravel package'],
    ['read-api', 'Read API'],
    ['mcp', 'MCP server'],
    ['alerts', 'Alerts'],
    ['limits', 'Plans & limits'],
    ['errors', 'Errors'],
] as const;

function Section({ id, title, children }: { id: string; title: string; children: ReactNode }) {
    return (
        <section id={id} className="scroll-mt-24 space-y-4 border-b py-10 first:pt-0 last:border-0">
            <h2 className="font-serif text-3xl tracking-tight">{title}</h2>
            {children}
        </section>
    );
}

const P = ({ children }: { children: ReactNode }) => (
    <p className="leading-relaxed text-muted-foreground">{children}</p>
);
const Code = ({ children }: { children: ReactNode }) => (
    <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-[0.85em] text-foreground">{children}</code>
);
const H3 = ({ children }: { children: ReactNode }) => <h3 className="pt-2 text-lg font-semibold">{children}</h3>;

function Endpoint({ method, path }: { method: 'GET' | 'POST'; path: string }) {
    return (
        <div className="flex items-center gap-3 rounded-lg border bg-card px-4 py-2.5 font-mono text-sm">
            <Badge variant={method === 'GET' ? 'secondary' : 'default'}>{method}</Badge>
            {path}
        </div>
    );
}

function Rows({ head, rows }: { head: string[]; rows: ReactNode[][] }) {
    return (
        <div className="rounded-lg border">
            <Table>
                <TableHeader>
                    <TableRow>
                        {head.map((cell) => (
                            <TableHead key={cell}>{cell}</TableHead>
                        ))}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {rows.map((row, index) => (
                        <TableRow key={index}>
                            {row.map((cell, column) => (
                                <TableCell key={column} className="align-top whitespace-normal">
                                    {cell}
                                </TableCell>
                            ))}
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
        </div>
    );
}

export default function Docs({ plans }: { plans: Plan[] }) {
    const base = typeof window === 'undefined' ? 'https://tailhark.example.com' : window.location.origin;

    const ingest = {
        curl: `curl -X POST ${base}/api/ingest/logs \\
  -H "Authorization: Bearer $TAILHARK_KEY" \\
  -H "Content-Type: application/json" \\
  -d '{"events":[{"level":"error","message":"Payment failed","context":{"order":42}}]}'`,
        JavaScript: `await fetch("${base}/api/ingest/logs", {
  method: "POST",
  headers: {
    Authorization: \`Bearer \${process.env.TAILHARK_KEY}\`,
    "Content-Type": "application/json",
  },
  body: JSON.stringify({
    events: [{ level: "error", message: "Payment failed", context: { order: 42 } }],
  }),
});`,
        Python: `import os, requests

requests.post(
    "${base}/api/ingest/logs",
    headers={"Authorization": f"Bearer {os.environ['TAILHARK_KEY']}"},
    json={"events": [{"level": "error", "message": "Payment failed", "context": {"order": 42}}]},
    timeout=2,
)`,
        PHP: `Http::withToken(env('TAILHARK_KEY'))
    ->timeout(2)
    ->post('${base}/api/ingest/logs', [
        'events' => [['level' => 'error', 'message' => 'Payment failed', 'context' => ['order' => 42]]],
    ]);`,
    };

    return (
        <ThemeProvider>
            <Head title="Documentation" />
            <SiteHeader />

            <div className="mx-auto grid max-w-6xl gap-12 px-6 py-10 lg:grid-cols-[13rem_1fr]">
                <aside className="hidden lg:block">
                    <nav className="sticky top-8 space-y-1 text-sm">
                        <p className="mb-3 text-xs font-medium tracking-wide text-muted-foreground uppercase">
                            Documentation
                        </p>
                        {SECTIONS.map(([id, label]) => (
                            <a
                                key={id}
                                href={`#${id}`}
                                className="block rounded-md px-3 py-1.5 text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground"
                            >
                                {label}
                            </a>
                        ))}
                    </nav>
                </aside>

                <main className="min-w-0">
                    <header className="mb-10 space-y-3">
                        <h1 className="font-serif text-5xl tracking-tight">Developer documentation</h1>
                        <p className="max-w-2xl text-lg text-muted-foreground">
                            Send logs from any language, read them back through the API and let an AI assistant watch
                            them for you.
                        </p>
                    </header>

                    <Section id="quickstart" title="Quickstart">
                        <ol className="list-decimal space-y-2 pl-5 text-muted-foreground">
                            <li>
                                Create an account and a <strong className="text-foreground">project</strong>. Copy its
                                API key: it is shown once.
                            </li>
                            <li>Send your first event with the example below.</li>
                            <li>
                                Open the <strong className="text-foreground">Monitor</strong>. The log appears within a
                                few seconds, with no refresh.
                            </li>
                        </ol>
                        <CodeBlock code={ingest.curl} />
                    </Section>

                    <Section id="authentication" title="Authentication">
                        <P>
                            There are two kinds of credentials, each for a different job. Neither works for the other.
                        </P>
                        <Rows
                            head={['Credential', 'Starts with', 'Used for', 'Scope']}
                            rows={[
                                [
                                    <strong key="k">Project API key</strong>,
                                    <Code key="p">thi_</Code>,
                                    'Sending logs',
                                    'One project, write-only',
                                ],
                                [
                                    <strong key="t">API token</strong>,
                                    <Code key="q">thp_</Code>,
                                    'Reading data, MCP server',
                                    'Your whole account, read-only',
                                ],
                            ]}
                        />
                        <P>
                            Both are sent as <Code>Authorization: Bearer &lt;credential&gt;</Code>. They are stored
                            hashed, so they are shown only once. Create tokens under{' '}
                            <strong className="text-foreground">API tokens</strong> in the app, and rotate a project key
                            with <strong className="text-foreground">New key</strong>: the old one stops working
                            immediately.
                        </P>
                    </Section>

                    <Section id="ingest" title="Send logs">
                        <Endpoint method="POST" path="/api/ingest/logs" />
                        <P>
                            Sends a batch of events and answers <Code>202</Code> immediately; they are stored in the
                            background. A batch is accepted whole or rejected whole.
                        </P>
                        <CodeTabs examples={ingest} />
                        <H3>Body</H3>
                        <Rows
                            head={['Field', 'Type', 'Rules']}
                            rows={[
                                [<Code key="a">events</Code>, 'array', 'Required. 1 to 500 events'],
                                [
                                    <Code key="b">level</Code>,
                                    'string',
                                    <>
                                        Required. <Code>info</Code>, <Code>warning</Code>, <Code>error</Code> or{' '}
                                        <Code>critical</Code>
                                    </>,
                                ],
                                [<Code key="c">message</Code>, 'string', 'Required. Not empty, up to 4096 characters'],
                                [<Code key="d">context</Code>, 'object', 'Optional. Any JSON, up to 16 KB serialized'],
                                [
                                    <Code key="e">occurred_at</Code>,
                                    'string',
                                    <>
                                        Optional. RFC 3339 with zone, e.g. <Code>2026-12-19T14:30:00Z</Code>. Defaults
                                        to now
                                    </>,
                                ],
                            ]}
                        />
                        <P>
                            Optionally send <Code>X-Batch-Id</Code> to tag the batch; it is echoed in the response.
                        </P>
                        <H3>Response</H3>
                        <CodeBlock
                            code={`HTTP/1.1 202 Accepted

{ "status": "accepted", "batch_id": "d84113b8-8160-43b6-a992-9f45ad137be5", "accepted": 1 }`}
                        />
                    </Section>

                    <Section id="laravel" title="Laravel package">
                        <P>
                            In a Laravel app you do not need to call the API yourself. The package hooks into your
                            default log channel, batches events per request, redacts secrets and never breaks your app.
                        </P>
                        <CodeBlock
                            code={`composer require tailhark/laravel

# .env
TAILHARK_URL=${base}
TAILHARK_KEY=thi_xxxxxxxxxxxxxxxx

php artisan tailhark:test`}
                        />
                        <P>
                            Until the package is on Packagist, install it from the repository as a path dependency: see{' '}
                            <Code>clients/laravel/README.md</Code>. From then on <Code>Log::error()</Code> and{' '}
                            <Code>report($exception)</Code> arrive in Tailhark. Keys containing <Code>password</Code>,{' '}
                            <Code>token</Code>, <Code>secret</Code> or <Code>authorization</Code> are replaced with{' '}
                            <Code>[redacted]</Code> before leaving your server.
                        </P>
                    </Section>

                    <Section id="read-api" title="Read API">
                        <P>
                            Read-only endpoints under <Code>/api/v1</Code>, authenticated with an API token. Results are
                            limited to your own projects. <Code>project</Code> is a project slug.
                        </P>
                        <Rows
                            head={['Endpoint', 'Parameters', 'Returns']}
                            rows={[
                                [
                                    <Code key="1">GET /api/v1/account</Code>,
                                    '—',
                                    'Your plan, its limits and today’s usage',
                                ],
                                [
                                    <Code key="2">GET /api/v1/projects</Code>,
                                    '—',
                                    'Projects with logs and errors in the last 24 h',
                                ],
                                [
                                    <Code key="3">GET /api/v1/logs</Code>,
                                    <>
                                        <Code>project</Code>, <Code>level</Code> (comma list), <Code>q</Code>,{' '}
                                        <Code>minutes</Code> (1–10080), <Code>limit</Code> (1–100, default 50)
                                    </>,
                                    'Log entries, newest first, with context',
                                ],
                                [
                                    <Code key="4">GET /api/v1/stats</Code>,
                                    <>
                                        <Code>project</Code>, <Code>hours</Code> (1–168, default 24)
                                    </>,
                                    'Volume by level, alerts fired and the top 10 errors',
                                ],
                                [
                                    <Code key="5">GET /api/v1/alerts</Code>,
                                    <>
                                        <Code>project</Code>, <Code>limit</Code> (1–100, default 20)
                                    </>,
                                    'Alerts that fired, newest first',
                                ],
                            ]}
                        />
                        <CodeBlock
                            code={`curl "${base}/api/v1/stats?project=billing-api&hours=6" \\
  -H "Authorization: Bearer $TAILHARK_TOKEN"

{
  "hours": 6,
  "logs": 187,
  "errors": 47,
  "by_level": { "info": 101, "warning": 39, "error": 38, "critical": 9 },
  "top_errors": [{ "message": "Payment failed: card declined", "count": 21 }],
  "alerts_fired": 0
}`}
                        />
                    </Section>

                    <Section id="mcp" title="MCP server">
                        <P>
                            The MCP server lets an AI assistant answer questions like “is billing-api healthy today?” or
                            “find the logs for order 4821” using the read API. It is read-only: it can look, never
                            change anything.
                        </P>
                        <CodeBlock
                            code={`{
  "mcpServers": {
    "tailhark": {
      "command": "node",
      "args": ["/path/to/tailhark/mcp/dist/index.js"],
      "env": {
        "TAILHARK_URL": "${base}",
        "TAILHARK_TOKEN": "thp_xxxxxxxxxxxxxxxx"
      }
    }
  }
}`}
                        />
                        <Rows
                            head={['Tool', 'Use it to']}
                            rows={[
                                [<Code key="1">list_projects</Code>, 'See projects and their 24 h activity'],
                                [
                                    <Code key="2">get_project_health</Code>,
                                    'Summarise a window: levels, alerts, top errors',
                                ],
                                [<Code key="3">search_logs</Code>, 'Find entries by project, level, text and time'],
                                [
                                    <Code key="4">list_recent_alerts</Code>,
                                    'See which alerts fired and if they were delivered',
                                ],
                                [<Code key="5">get_account_usage</Code>, 'Check plan limits and today’s usage'],
                            ]}
                        />
                    </Section>

                    <Section id="alerts" title="Alerts">
                        <P>
                            An <strong className="text-foreground">alert rule</strong> lives on a project: when at least
                            N logs of a level arrive within a window of minutes, Tailhark notifies you once per window.
                            The notification goes to an <strong className="text-foreground">integration</strong>, which
                            you define once and reuse across rules.
                        </P>
                        <Rows
                            head={['Integration', 'Delivers', 'Notes']}
                            rows={[
                                ['Email', 'A message with a link to the project', 'Available on every plan'],
                                [
                                    'Slack',
                                    'A text message to a channel',
                                    <>
                                        Needs an Incoming Webhook URL (<Code key="s">hooks.slack.com</Code>)
                                    </>,
                                ],
                                ['Webhook', 'A JSON POST with rule, project, level and count', 'Any HTTP(S) endpoint'],
                            ]}
                        />
                        <P>Use the Test button on an integration to send a sample alert before relying on it.</P>
                    </Section>

                    <Section id="limits" title="Plans & limits">
                        <Rows
                            head={['', ...plans.map((plan) => plan.name)]}
                            rows={[
                                [
                                    'Price',
                                    ...plans.map((plan) =>
                                        plan.price_usd === 0 ? 'Free' : `$${plan.price_usd} / month`,
                                    ),
                                ],
                                ['Projects', ...plans.map((plan) => plan.max_projects ?? 'Unlimited')],
                                ['Events per day', ...plans.map((plan) => formatNumber(plan.events_per_day))],
                                ['Retention', ...plans.map((plan) => `${plan.retention_days} days`)],
                                ['Alert channels', ...plans.map((plan) => plan.channels.join(', '))],
                            ]}
                        />
                        <P>
                            Past the daily event limit, ingestion answers <Code>429 quota_exceeded</Code> and the whole
                            batch is refused until midnight UTC. The count is by arrival time, not by{' '}
                            <Code>occurred_at</Code>. Logs older than the plan’s retention are deleted every night.
                        </P>
                    </Section>

                    <Section id="errors" title="Errors">
                        <P>
                            Errors are JSON: <Code>{'{ "error": "code", "message": "…" }'}</Code>.
                        </P>
                        <Rows
                            head={['Status', 'error', 'Meaning']}
                            rows={[
                                ['401', <Code key="1">unauthorized</Code>, 'Missing or invalid key or token'],
                                [
                                    '403',
                                    <Code key="2">project_inactive</Code>,
                                    'The project is paused; it does not accept logs',
                                ],
                                ['404', <Code key="3">not_found</Code>, 'No project with that slug in your account'],
                                ['413', <Code key="4">payload_too_large</Code>, 'More than 500 events in one batch'],
                                [
                                    '422',
                                    <Code key="5">validation_failed</Code>,
                                    <>
                                        An event is invalid; <Code>details</Code> says which and why
                                    </>,
                                ],
                                [
                                    '422',
                                    <Code key="6">invalid_level</Code>,
                                    'The level filter is not info, warning, error or critical',
                                ],
                                [
                                    '429',
                                    <Code key="7">quota_exceeded</Code>,
                                    'The daily event limit of your plan was reached',
                                ],
                            ]}
                        />
                    </Section>
                </main>
            </div>

            <SiteFooter />
        </ThemeProvider>
    );
}
