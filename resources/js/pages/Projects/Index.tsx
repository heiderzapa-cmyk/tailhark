import { Head, Link, usePage } from '@inertiajs/react';
import { Plus } from 'lucide-react';

import { PageHeader } from '@/components/page-header';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { formatNumber } from '@/lib/format';
import { withAppLayout } from '@/layouts/app-layout';
import type { ProjectSummary, SharedProps } from '@/types';

export default function ProjectsIndex({ projects }: { projects: ProjectSummary[] }) {
    const isAdmin = usePage<SharedProps>().props.auth.user?.is_admin ?? false;

    return (
        <>
            <Head title="Projects" />
            <PageHeader title="Projects" description="Applications sending logs to this monitor.">
                <Button asChild>
                    <Link href="/projects/create">
                        <Plus className="size-4" /> New project
                    </Link>
                </Button>
            </PageHeader>

            <Card>
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Project</TableHead>
                                {isAdmin && <TableHead>Owner</TableHead>}
                                <TableHead>Environment</TableHead>
                                <TableHead>Status</TableHead>
                                <TableHead className="text-right">Logs (24h)</TableHead>
                                <TableHead className="text-right">Errors (24h)</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {projects.length === 0 && (
                                <TableRow>
                                    <TableCell
                                        colSpan={isAdmin ? 6 : 5}
                                        className="h-24 text-center text-muted-foreground"
                                    >
                                        No projects yet. Create one to get an API key.
                                    </TableCell>
                                </TableRow>
                            )}
                            {projects.map((project) => (
                                <TableRow key={project.id}>
                                    <TableCell>
                                        <Link href={`/projects/${project.id}`} className="font-medium hover:underline">
                                            {project.name}
                                        </Link>
                                        <p className="font-mono text-xs text-muted-foreground">{project.slug}</p>
                                    </TableCell>
                                    {isAdmin && <TableCell>{project.owner}</TableCell>}
                                    <TableCell>
                                        <Badge variant="outline" className="capitalize">
                                            {project.environment}
                                        </Badge>
                                    </TableCell>
                                    <TableCell>
                                        <Badge variant={project.is_active ? 'secondary' : 'outline'}>
                                            {project.is_active ? 'Active' : 'Paused'}
                                        </Badge>
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        {formatNumber(project.logs)}
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        <span
                                            className={
                                                project.errors > 0
                                                    ? 'font-medium text-red-600 dark:text-red-400'
                                                    : 'text-muted-foreground'
                                            }
                                        >
                                            {formatNumber(project.errors)}
                                        </span>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </>
    );
}

ProjectsIndex.layout = withAppLayout;
