import { Head, Link, router, usePage } from '@inertiajs/react';
import { KeyRound, Pencil, Plus, Trash2 } from 'lucide-react';

import { ConfirmButton } from '@/components/confirm-button';
import { LevelBadge } from '@/components/level-badge';
import { LogsChart } from '@/components/logs-chart';
import { LogsTable } from '@/components/logs-table';
import { PageHeader } from '@/components/page-header';
import { SecretReveal } from '@/components/secret-reveal';
import { RuleDialog } from '@/components/rule-dialog';
import { StatCard } from '@/components/stat-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { formatNumber } from '@/lib/format';
import { withAppLayout } from '@/layouts/app-layout';
import {
    type AlertRule,
    type Bucket,
    CHANNEL_LABELS,
    type IntegrationOption,
    type LogRow,
    type Project,
} from '@/types';
import { AlertTriangle, ScrollText } from 'lucide-react';
import { useLiveMonitor } from '@/hooks/use-live-monitor';

interface Props {
    project: Project;
    stats: { logs: number; errors: number };
    series: Bucket[];
    recent_logs: LogRow[];
    rules: AlertRule[];
    integrations: IntegrationOption[];
    can_manage: boolean;
}

function destinationLabel(rule: AlertRule, integrations: IntegrationOption[]) {
    const integration = integrations.find((item) => item.id === rule.integration_id);
    if (integration) return `${integration.name} · ${CHANNEL_LABELS[integration.channel]}`;

    return `${CHANNEL_LABELS[rule.channel]} · ${rule.channel === 'email' ? rule.email : rule.webhook_url}`;
}

const LIVE_PROPS = ['stats', 'series', 'recent_logs'];

export default function ProjectsShow({ project, stats, series, recent_logs, rules, integrations, can_manage }: Props) {
    useLiveMonitor(LIVE_PROPS, project.id);
    const page = usePage() as unknown as { flash?: Record<string, unknown> };
    const apiKey = typeof page.flash?.api_key === 'string' ? page.flash.api_key : null;
    const base = `/projects/${project.id}`;

    const toggle = (rule: AlertRule) =>
        router.put(
            `${base}/alert-rules/${rule.id}`,
            { ...rule, is_enabled: !rule.is_enabled },
            { preserveScroll: true },
        );

    return (
        <>
            <Head title={project.name} />
            <PageHeader title={project.name} description={`${project.slug} · ${project.environment}`}>
                <Badge variant={project.is_active ? 'secondary' : 'outline'}>
                    {project.is_active ? 'Active' : 'Paused'}
                </Badge>
                {can_manage && (
                    <>
                        <Button variant="outline" asChild>
                            <Link href={`${base}/edit`}>
                                <Pencil className="size-4" /> Edit
                            </Link>
                        </Button>
                        <ConfirmButton
                            title="Regenerate API key?"
                            description="The current key stops working immediately. Update every service that sends logs with the new key."
                            actionLabel="Regenerate"
                            onConfirm={() => router.post(`${base}/api-key`)}
                        >
                            <Button variant="outline">
                                <KeyRound className="size-4" /> New key
                            </Button>
                        </ConfirmButton>
                        <ConfirmButton
                            title="Delete this project?"
                            description="All its logs, alert rules and alert history are deleted permanently. This cannot be undone."
                            actionLabel="Delete project"
                            destructive
                            onConfirm={() => router.delete(base)}
                        >
                            <Button variant="outline" size="icon" aria-label="Delete project">
                                <Trash2 className="size-4 text-destructive" />
                            </Button>
                        </ConfirmButton>
                    </>
                )}
            </PageHeader>

            {can_manage && apiKey && <SecretReveal title="Your API key" secret={apiKey} />}

            <div className="grid gap-4 sm:grid-cols-2">
                <StatCard label="Logs (24h)" value={formatNumber(stats.logs)} icon={ScrollText} />
                <StatCard
                    label="Errors (24h)"
                    value={formatNumber(stats.errors)}
                    icon={AlertTriangle}
                    tone={stats.errors > 0 ? 'danger' : 'default'}
                />
            </div>

            <Card>
                <CardHeader>
                    <CardTitle>Log volume</CardTitle>
                    <CardDescription>Events per hour by level</CardDescription>
                </CardHeader>
                <CardContent>
                    <LogsChart series={series} />
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <div className="space-y-1.5">
                        <CardTitle>Alert rules</CardTitle>
                        <CardDescription>
                            Send an alert to one of your integrations when a level crosses a threshold.
                        </CardDescription>
                    </div>
                    {can_manage && (
                        <CardAction>
                            <RuleDialog projectId={project.id} integrations={integrations}>
                                <Button size="sm">
                                    <Plus className="size-4" /> Add rule
                                </Button>
                            </RuleDialog>
                        </CardAction>
                    )}
                </CardHeader>
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Name</TableHead>
                                <TableHead>Condition</TableHead>
                                <TableHead>Enabled</TableHead>
                                <TableHead className="w-24" />
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {rules.length === 0 && (
                                <TableRow>
                                    <TableCell colSpan={4} className="h-20 text-center text-muted-foreground">
                                        No alert rules yet.
                                    </TableCell>
                                </TableRow>
                            )}
                            {rules.map((rule) => (
                                <TableRow key={rule.id}>
                                    <TableCell>
                                        <p className="font-medium">{rule.name}</p>
                                        <p className="max-w-xs truncate font-mono text-xs text-muted-foreground">
                                            {destinationLabel(rule, integrations)}
                                        </p>
                                    </TableCell>
                                    <TableCell>
                                        <span className="flex flex-wrap items-center gap-1.5 text-sm">
                                            ≥ {rule.threshold_count} <LevelBadge level={rule.level} /> in{' '}
                                            {rule.window_minutes} min
                                        </span>
                                    </TableCell>
                                    <TableCell>
                                        <Switch
                                            checked={rule.is_enabled}
                                            disabled={!can_manage}
                                            onCheckedChange={() => toggle(rule)}
                                            aria-label={`Toggle ${rule.name}`}
                                        />
                                    </TableCell>
                                    <TableCell className="text-right">
                                        {can_manage && (
                                            <>
                                                <RuleDialog
                                                    projectId={project.id}
                                                    rule={rule}
                                                    integrations={integrations}
                                                >
                                                    <Button variant="ghost" size="icon" aria-label="Edit rule">
                                                        <Pencil className="size-4" />
                                                    </Button>
                                                </RuleDialog>
                                                <ConfirmButton
                                                    title="Delete alert rule?"
                                                    description={`"${rule.name}" will stop alerting.`}
                                                    actionLabel="Delete"
                                                    destructive
                                                    onConfirm={() =>
                                                        router.delete(`${base}/alert-rules/${rule.id}`, {
                                                            preserveScroll: true,
                                                        })
                                                    }
                                                >
                                                    <Button variant="ghost" size="icon" aria-label="Delete rule">
                                                        <Trash2 className="size-4 text-destructive" />
                                                    </Button>
                                                </ConfirmButton>
                                            </>
                                        )}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <div className="space-y-1.5">
                        <CardTitle>Latest logs</CardTitle>
                        <CardDescription>Most recent events from this project</CardDescription>
                    </div>
                    <CardAction>
                        <Button variant="outline" size="sm" asChild>
                            <Link href={`/logs?project=${project.id}`}>View all</Link>
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent>
                    <LogsTable logs={recent_logs} showProject={false} />
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>Send logs</CardTitle>
                    <CardDescription>POST batches of up to 500 events to the ingestion API.</CardDescription>
                </CardHeader>
                <CardContent>
                    <pre className="overflow-x-auto rounded-md border bg-muted/50 p-4 font-mono text-xs leading-relaxed">{`curl -X POST ${typeof window === 'undefined' ? '' : window.location.origin}/api/ingest/logs \\
  -H "Authorization: Bearer YOUR_API_KEY" \\
  -H "Content-Type: application/json" \\
  -d '{"events":[{"level":"error","message":"Payment failed","context":{"order":42}}]}'`}</pre>
                </CardContent>
            </Card>
        </>
    );
}

ProjectsShow.layout = withAppLayout;
