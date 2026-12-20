import { Head, Link, router } from '@inertiajs/react';
import { Activity, AlertTriangle, BellRing, FolderKanban, Pause, Play, ScrollText } from 'lucide-react';

import { LogsChart } from '@/components/logs-chart';
import { LogsTable } from '@/components/logs-table';
import { PageHeader } from '@/components/page-header';
import { StatCard } from '@/components/stat-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { formatNumber, timeAgo } from '@/lib/format';
import { withAppLayout } from '@/layouts/app-layout';
import type { Bucket, LogRow } from '@/types';
import { useLiveMonitor } from '@/hooks/use-live-monitor';

interface AlertRow {
    id: number;
    rule: string;
    project: string;
    count: number;
    status: string;
    triggered_at: string;
}

interface Props {
    stats: {
        projects: number;
        active_projects: number;
        logs: number;
        errors: number;
        alerts: number;
        enabled_rules: number;
    };
    series: Bucket[];
    recent_logs: LogRow[];
    recent_alerts: AlertRow[];
    top_projects: { id: number; name: string; errors: number; logs: number }[];
    projects: [number, string][];
    selected_project: number | null;
}

const ALL = 'all';

const LIVE_PROPS = ['stats', 'series', 'recent_logs', 'recent_alerts', 'top_projects'];

export default function Dashboard({
    stats,
    series,
    recent_logs,
    recent_alerts,
    top_projects,
    projects,
    selected_project,
}: Props) {
    const { enabled: live, toggle: toggleLive, status } = useLiveMonitor(LIVE_PROPS, selected_project);

    const errorRate = stats.logs > 0 ? ((stats.errors / stats.logs) * 100).toFixed(1) : '0.0';

    return (
        <>
            <Head title="Monitor" />
            <PageHeader title="Monitor" description="Log activity across your projects over the last 24 hours.">
                <Select
                    value={selected_project ? String(selected_project) : ALL}
                    onValueChange={(value) =>
                        router.get('/dashboard', value === ALL ? {} : { project: value }, { preserveScroll: true })
                    }
                >
                    <SelectTrigger className="w-48">
                        <SelectValue placeholder="All projects" />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem value={ALL}>All projects</SelectItem>
                        {projects.map(([id, name]) => (
                            <SelectItem key={id} value={String(id)}>
                                {name}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
                <Button variant="outline" onClick={toggleLive}>
                    {live ? <Pause className="size-4" /> : <Play className="size-4" />}
                    {!live
                        ? 'Paused'
                        : status === 'connected'
                          ? 'Live'
                          : status === 'polling'
                            ? 'Auto-refresh'
                            : 'Reconnecting…'}
                    {live && (
                        <span
                            className={`size-2 animate-pulse rounded-full ${status === 'connected' ? 'bg-emerald-500' : 'bg-amber-500'}`}
                        />
                    )}
                </Button>
            </PageHeader>

            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <StatCard
                    label="Logs (24h)"
                    value={formatNumber(stats.logs)}
                    hint={`${stats.projects} ${stats.projects === 1 ? 'project' : 'projects'} in total`}
                    icon={ScrollText}
                />
                <StatCard
                    label="Errors (24h)"
                    value={formatNumber(stats.errors)}
                    hint={`${errorRate}% error rate`}
                    icon={AlertTriangle}
                    tone={stats.errors > 0 ? 'danger' : 'default'}
                />
                <StatCard
                    label="Alerts fired (24h)"
                    value={formatNumber(stats.alerts)}
                    hint={`${stats.enabled_rules} active rules`}
                    icon={BellRing}
                    tone={stats.alerts > 0 ? 'warning' : 'default'}
                />
                <StatCard
                    label="Active projects"
                    value={formatNumber(stats.active_projects)}
                    hint={`of ${stats.projects} total`}
                    icon={FolderKanban}
                />
            </div>

            <div className="grid gap-4 lg:grid-cols-3">
                <Card className="lg:col-span-2">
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
                        <CardTitle>Noisiest projects</CardTitle>
                        <CardDescription>By errors in the last 24h</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        {top_projects.length === 0 && <p className="text-sm text-muted-foreground">No projects yet.</p>}
                        {top_projects.map((project) => (
                            <Link
                                key={project.id}
                                href={`/projects/${project.id}`}
                                className="flex items-center justify-between gap-3 hover:underline"
                            >
                                <span className="truncate text-sm font-medium">{project.name}</span>
                                <span className="flex shrink-0 items-center gap-2 text-xs text-muted-foreground tabular-nums">
                                    {formatNumber(project.logs)} logs
                                    <Badge variant={project.errors > 0 ? 'destructive' : 'secondary'}>
                                        {formatNumber(project.errors)} errors
                                    </Badge>
                                </span>
                            </Link>
                        ))}
                    </CardContent>
                </Card>
            </div>

            <div className="grid gap-4 xl:grid-cols-3">
                <Card className="xl:col-span-2">
                    <CardHeader>
                        <div className="space-y-1.5">
                            <CardTitle className="flex items-center gap-2">
                                <Activity className="size-4" /> Latest logs
                            </CardTitle>
                            <CardDescription>Most recent events received</CardDescription>
                        </div>
                        <CardAction>
                            <Button variant="outline" size="sm" asChild>
                                <Link href={selected_project ? `/logs?project=${selected_project}` : '/logs'}>
                                    View all
                                </Link>
                            </Button>
                        </CardAction>
                    </CardHeader>
                    <CardContent>
                        <LogsTable logs={recent_logs} />
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2">
                            <BellRing className="size-4" /> Recent alerts
                        </CardTitle>
                        <CardDescription>Rules that reached their threshold</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        {recent_alerts.length === 0 && (
                            <p className="text-sm text-muted-foreground">No alerts have fired.</p>
                        )}
                        {recent_alerts.map((alert) => (
                            <div key={alert.id} className="flex items-start justify-between gap-3">
                                <div className="min-w-0 space-y-0.5">
                                    <p className="truncate text-sm font-medium">{alert.rule}</p>
                                    <p className="truncate text-xs text-muted-foreground">
                                        {alert.project} · {alert.count} events · {timeAgo(alert.triggered_at)}
                                    </p>
                                </div>
                                <Badge variant={alert.status === 'sent' ? 'secondary' : 'destructive'}>
                                    {alert.status}
                                </Badge>
                            </div>
                        ))}
                    </CardContent>
                </Card>
            </div>
        </>
    );
}

Dashboard.layout = withAppLayout;
