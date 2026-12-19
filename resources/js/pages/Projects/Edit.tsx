import { Head } from '@inertiajs/react';

import { PageHeader } from '@/components/page-header';
import { ProjectForm } from '@/components/project-form';
import { Card, CardContent } from '@/components/ui/card';
import { withAppLayout } from '@/layouts/app-layout';
import type { Project } from '@/types';

export default function ProjectsEdit({ project, environments }: { project: Project; environments: string[] }) {
    return (
        <>
            <Head title={`Edit ${project.name}`} />
            <PageHeader title={`Edit ${project.name}`} />
            <Card className="max-w-2xl">
                <CardContent>
                    <ProjectForm
                        action={`/projects/${project.id}`}
                        method="put"
                        environments={environments}
                        project={project}
                        cancelHref={`/projects/${project.id}`}
                        submitLabel="Save changes"
                    />
                </CardContent>
            </Card>
        </>
    );
}

ProjectsEdit.layout = withAppLayout;
