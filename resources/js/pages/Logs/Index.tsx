import { Head, Link, router } from '@inertiajs/react';
import { Search } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { LogsTable } from '@/components/logs-table';
import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { formatNumber } from '@/lib/format';
import { withAppLayout } from '@/layouts/app-layout';
import { LEVELS, type LogRow, type Paginated } from '@/types';
import { useLiveMonitor } from '@/hooks/use-live-monitor';

interface Filters {
    project: number | null;
    level: string | null;
    q: string | null;
}

interface Props {
    logs: Paginated<LogRow>;
    projects: [number, string][];
    filters: Filters;
}

const ALL = 'all';

const LIVE_PROPS = ['logs'];

export default function LogsIndex({ logs, projects, filters }: Props) {
    useLiveMonitor(LIVE_PROPS, filters.project);
    const [term, setTerm] = useState(filters.q ?? '');

    const visit = (next: Partial<Record<keyof Filters, string | number | null>>) => {
        const merged = { project: filters.project, level: filters.level, q: filters.q, ...next };
        const query = Object.fromEntries(
            Object.entries(merged).filter(([, value]) => value !== null && value !== '' && value !== ALL),
        );
        router.get('/logs', query, { preserveState: true, preserveScroll: true });
    };

    const search = (event: FormEvent) => {
        event.preventDefault();
        visit({ q: term.trim() });
    };

    const pageUrl = (url: string | null) => url ?? undefined;

    return (
        <>
            <Head title="Logs" />
            <PageHeader title="Logs" description={`${formatNumber(logs.total)} events match your filters.`} />

            <Card>
                <CardContent className="space-y-4">
                    <div className="flex flex-wrap gap-3">
                        <form onSubmit={search} className="relative min-w-60 flex-1">
                            <Search className="absolute top-2.5 left-3 size-4 text-muted-foreground" />
                            <Input
                                value={term}
                                onChange={(event) => setTerm(event.target.value)}
                                placeholder="Search messages…"
                                className="pl-9"
                            />
                        </form>
                        <Select
                            value={filters.project ? String(filters.project) : ALL}
                            onValueChange={(value) => visit({ project: value })}
                        >
                            <SelectTrigger className="w-44">
                                <SelectValue />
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
                        <Select value={filters.level ?? ALL} onValueChange={(value) => visit({ level: value })}>
                            <SelectTrigger className="w-40">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value={ALL}>All levels</SelectItem>
                                {LEVELS.map((level) => (
                                    <SelectItem key={level} value={level} className="capitalize">
                                        {level}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                    </div>

                    <LogsTable logs={logs.data} />

                    <div className="flex items-center justify-between text-sm text-muted-foreground">
                        <span>
                            {logs.from ?? 0}–{logs.to ?? 0} of {formatNumber(logs.total)}
                        </span>
                        <div className="flex gap-2">
                            <Button
                                variant="outline"
                                size="sm"
                                disabled={!logs.prev_page_url}
                                asChild={!!logs.prev_page_url}
                            >
                                {logs.prev_page_url ? (
                                    <Link href={pageUrl(logs.prev_page_url)!} preserveScroll>
                                        Previous
                                    </Link>
                                ) : (
                                    <span>Previous</span>
                                )}
                            </Button>
                            <Button
                                variant="outline"
                                size="sm"
                                disabled={!logs.next_page_url}
                                asChild={!!logs.next_page_url}
                            >
                                {logs.next_page_url ? (
                                    <Link href={pageUrl(logs.next_page_url)!} preserveScroll>
                                        Next
                                    </Link>
                                ) : (
                                    <span>Next</span>
                                )}
                            </Button>
                        </div>
                    </div>
                </CardContent>
            </Card>
        </>
    );
}

LogsIndex.layout = withAppLayout;
