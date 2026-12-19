import { Link } from '@inertiajs/react';

import { LevelBadge } from '@/components/level-badge';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { formatDateTime } from '@/lib/format';
import type { LogRow } from '@/types';

export function LogsTable({ logs, showProject = true }: { logs: LogRow[]; showProject?: boolean }) {
    return (
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead className="w-28">Level</TableHead>
                    <TableHead>Message</TableHead>
                    {showProject && <TableHead className="w-40">Project</TableHead>}
                    <TableHead className="w-44 text-right">Time</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {logs.length === 0 && (
                    <TableRow>
                        <TableCell colSpan={showProject ? 4 : 3} className="h-24 text-center text-muted-foreground">
                            No logs yet.
                        </TableCell>
                    </TableRow>
                )}
                {logs.map((log) => (
                    <TableRow key={log.id}>
                        <TableCell>
                            <LevelBadge level={log.level} />
                        </TableCell>
                        <TableCell className="max-w-xl truncate font-mono text-xs">{log.message}</TableCell>
                        {showProject && (
                            <TableCell>
                                <Link href={`/projects/${log.project_id}`} className="hover:underline">
                                    {log.project}
                                </Link>
                            </TableCell>
                        )}
                        <TableCell className="text-right text-xs text-muted-foreground tabular-nums">
                            {formatDateTime(log.occurred_at)}
                        </TableCell>
                    </TableRow>
                ))}
            </TableBody>
        </Table>
    );
}
