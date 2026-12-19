import { Head } from '@inertiajs/react';

import { PageHeader } from '@/components/page-header';
import { ProjectForm } from '@/components/project-form';
import { Card, CardContent } from '@/components/ui/card';
import { withAppLayout } from '@/layouts/app-layout';

export default function ProjectsCreate({ environments }: { environments: string[] }) {
    return (
        <>
            <Head title="New project" />
            <PageHeader title="New project" description="You will get an API key to start sending logs." />
            <Card className="max-w-2xl">
                <CardContent>
                    <ProjectForm
                        action="/projects"
                        method="post"
                        environments={environments}
                        cancelHref="/projects"
                        submitLabel="Create project"
                    />
                </CardContent>
            </Card>
        </>
    );
}

ProjectsCreate.layout = withAppLayout;
