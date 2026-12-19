import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';
import type { Project } from '@/types';

interface Props {
    action: string;
    method: 'post' | 'put';
    environments: string[];
    project?: Project;
    cancelHref: string;
    submitLabel: string;
}

export function ProjectForm({ action, method, environments, project, cancelHref, submitLabel }: Props) {
    const [environment, setEnvironment] = useState(project?.environment ?? environments[0]);

    return (
        <Form action={action} method={method} className="space-y-5">
            {({ errors, processing }) => (
                <>
                    <div className="space-y-2">
                        <Label htmlFor="name">Name</Label>
                        <Input id="name" name="name" defaultValue={project?.name} placeholder="Billing API" required />
                        {errors.name && <p className="text-sm text-destructive">{errors.name}</p>}
                    </div>
                    <div className="space-y-2">
                        <Label htmlFor="slug">Slug</Label>
                        <Input
                            id="slug"
                            name="slug"
                            defaultValue={project?.slug}
                            placeholder="billing-api"
                            className="font-mono"
                            required
                        />
                        {errors.slug && <p className="text-sm text-destructive">{errors.slug}</p>}
                    </div>
                    <div className="space-y-2">
                        <Label>Environment</Label>
                        <Select value={environment} onValueChange={setEnvironment}>
                            <SelectTrigger className="w-full capitalize">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                {environments.map((value) => (
                                    <SelectItem key={value} value={value} className="capitalize">
                                        {value}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                        <input type="hidden" name="environment" value={environment} />
                        {errors.environment && <p className="text-sm text-destructive">{errors.environment}</p>}
                    </div>
                    {project && (
                        <div className="flex items-center justify-between rounded-lg border p-4">
                            <div className="space-y-0.5">
                                <Label htmlFor="is_active">Accept logs</Label>
                                <p className="text-sm text-muted-foreground">
                                    When off, the ingestion API rejects this project's key.
                                </p>
                            </div>
                            <Switch id="is_active" name="is_active" value="1" defaultChecked={project.is_active} />
                        </div>
                    )}
                    <div className="flex justify-end gap-2">
                        <Button variant="outline" asChild>
                            <Link href={cancelHref}>Cancel</Link>
                        </Button>
                        <Button type="submit" disabled={processing}>
                            {submitLabel}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}
