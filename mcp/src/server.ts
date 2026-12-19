import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';

import { TailharkClient, TailharkError } from './client.js';

interface LogItem {
    project: string | null;
    level: string;
    message: string;
    context: unknown;
    occurred_at: string;
}

interface Stats {
    hours: number;
    logs: number;
    errors: number;
    by_level: Record<string, number>;
    top_errors: { message: string; count: number }[];
    alerts_fired: number;
}

const CONTEXT_LIMIT = 600;

const text = (value: string) => ({ content: [{ type: 'text' as const, text: value }] });
const failure = (error: unknown) => ({
    isError: true,
    ...text(error instanceof TailharkError ? error.message : `Unexpected error: ${String(error)}`),
});

/** Runs a tool and turns API failures into an error result the model can read and act on. */
async function guarded(run: () => Promise<string>) {
    try {
        return text(await run());
    } catch (error) {
        return failure(error);
    }
}

export function formatLog(log: LogItem): string {
    let line = `${log.occurred_at} [${log.level}] ${log.project ?? '?'}: ${log.message}`;
    if (log.context && Object.keys(log.context as object).length > 0) {
        const context = JSON.stringify(log.context);
        line += `\n    context: ${context.length > CONTEXT_LIMIT ? `${context.slice(0, CONTEXT_LIMIT)}… (truncated)` : context}`;
    }

    return line;
}

const readOnly = { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false };

export function createServer(client: TailharkClient): McpServer {
    const server = new McpServer({ name: 'tailhark', version: '0.1.0' });

    server.registerTool(
        'list_projects',
        {
            title: 'List projects',
            description:
                'List the Tailhark projects of the account with their environment and the number of logs and errors in the last 24 hours. Start here to learn the project slugs the other tools expect.',
            annotations: readOnly,
        },
        () =>
            guarded(async () => {
                const { data } = await client.get<{
                    data: {
                        name: string;
                        slug: string;
                        environment: string;
                        is_active: boolean;
                        logs_24h: number;
                        errors_24h: number;
                    }[];
                }>('projects');
                if (data.length === 0) return 'The account has no projects yet.';

                return data
                    .map(
                        (project) =>
                            `${project.slug} (${project.environment}${project.is_active ? '' : ', paused'}): ${project.logs_24h} logs, ${project.errors_24h} errors in 24h`,
                    )
                    .join('\n');
            }),
    );

    server.registerTool(
        'get_project_health',
        {
            title: 'Get project health',
            description:
                'Summarise a time window: log volume by level, how many alerts fired and the most frequent errors. Use it to judge whether something is wrong before reading individual logs. Omit `project` to cover every project.',
            inputSchema: {
                project: z.string().optional().describe('Project slug, as returned by list_projects.'),
                hours: z.number().int().min(1).max(168).default(24).describe('Hours to look back, 1 to 168.'),
            },
            annotations: readOnly,
        },
        ({ project, hours }) =>
            guarded(async () => {
                const stats = await client.get<Stats>('stats', { project, hours });
                const levels = Object.entries(stats.by_level)
                    .map(([level, count]) => `${level}: ${count}`)
                    .join(', ');
                const top = stats.top_errors.length
                    ? stats.top_errors.map((error) => `  ${error.count}× ${error.message}`).join('\n')
                    : '  none';

                return [
                    `Last ${stats.hours}h${project ? ` · ${project}` : ' · all projects'}`,
                    `${stats.logs} logs (${levels}); ${stats.errors} errors; ${stats.alerts_fired} alerts fired`,
                    'Top errors:',
                    top,
                ].join('\n');
            }),
    );

    server.registerTool(
        'search_logs',
        {
            title: 'Search logs',
            description:
                'Find log entries, newest first. Filter by project, level (one or a comma list of info, warning, error, critical), text in the message and how far back to look. Each entry includes its structured context.',
            inputSchema: {
                project: z.string().optional().describe('Project slug. Omit to search every project.'),
                level: z.string().optional().describe('For example "error" or "error,critical".'),
                query: z.string().optional().describe('Text the message must contain.'),
                minutes: z
                    .number()
                    .int()
                    .min(1)
                    .max(10080)
                    .optional()
                    .describe('Only entries from the last N minutes.'),
                limit: z.number().int().min(1).max(100).default(20).describe('Maximum entries, up to 100.'),
            },
            annotations: readOnly,
        },
        ({ project, level, query, minutes, limit }) =>
            guarded(async () => {
                const { data } = await client.get<{ data: LogItem[] }>('logs', {
                    project,
                    level,
                    q: query,
                    minutes,
                    limit,
                });
                if (data.length === 0) return 'No log entries match.';

                return `${data.length} entries, newest first:\n${data.map(formatLog).join('\n')}`;
            }),
    );

    server.registerTool(
        'list_recent_alerts',
        {
            title: 'List recent alerts',
            description:
                'List the alerts that fired most recently, with the rule, the project, how many matching logs triggered it and whether the notification was delivered (sent) or not (failed).',
            inputSchema: {
                project: z.string().optional().describe('Project slug. Omit for every project.'),
                limit: z.number().int().min(1).max(100).default(10),
            },
            annotations: readOnly,
        },
        ({ project, limit }) =>
            guarded(async () => {
                const { data } = await client.get<{
                    data: {
                        rule: string | null;
                        project: string | null;
                        count: number;
                        status: string;
                        triggered_at: string;
                    }[];
                }>('alerts', { project, limit });
                if (data.length === 0) return 'No alerts have fired.';

                return data
                    .map(
                        (alert) =>
                            `${alert.triggered_at} ${alert.project}: "${alert.rule}" matched ${alert.count} logs (${alert.status})`,
                    )
                    .join('\n');
            }),
    );

    server.registerTool(
        'get_account_usage',
        {
            title: 'Get plan and usage',
            description:
                "Show the account's plan, its limits and today's usage, to explain why ingestion might be refused with a quota error.",
            annotations: readOnly,
        },
        () =>
            guarded(async () => {
                const account = await client.get<{
                    plan: { name: string; events_per_day: number; max_projects: number | null; retention_days: number };
                    usage: { projects: number; events_today: number };
                }>('account');
                const { plan, usage } = account;

                return [
                    `Plan: ${plan.name}`,
                    `Events today: ${usage.events_today} of ${plan.events_per_day}`,
                    `Projects: ${usage.projects} of ${plan.max_projects ?? 'unlimited'}`,
                    `Retention: ${plan.retention_days} days`,
                ].join('\n');
            }),
    );

    return server;
}
