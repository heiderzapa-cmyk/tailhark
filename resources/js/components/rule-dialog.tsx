import { Form, Link } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';
import { type AlertRule, CHANNEL_LABELS, type IntegrationOption, LEVELS } from '@/types';

interface Props {
    projectId: number;
    rule?: AlertRule;
    integrations: IntegrationOption[];
    children: ReactNode;
}

const NONE = 'none';

export function RuleDialog({ projectId, rule, integrations, children }: Props) {
    const [open, setOpen] = useState(false);
    const [level, setLevel] = useState<string>(rule?.level ?? 'error');
    // A rule created before integrations existed keeps its own destination until one is chosen.
    const legacy = rule && !rule.integration_id ? rule : null;
    const [integrationId, setIntegrationId] = useState<string>(
        rule
            ? rule.integration_id
                ? String(rule.integration_id)
                : ''
            : integrations[0]
              ? String(integrations[0].id)
              : '',
    );
    const base = `/projects/${projectId}/alert-rules`;

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{children}</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{rule ? 'Edit alert rule' : 'New alert rule'}</DialogTitle>
                    <DialogDescription>
                        Notifies you when enough events of a level arrive within the time window.
                    </DialogDescription>
                </DialogHeader>
                <Form
                    action={rule ? `${base}/${rule.id}` : base}
                    method={rule ? 'put' : 'post'}
                    onSuccess={() => setOpen(false)}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="space-y-2">
                                <Label htmlFor="rule-name">Name</Label>
                                <Input
                                    id="rule-name"
                                    name="name"
                                    defaultValue={rule?.name}
                                    placeholder="Too many errors"
                                    required
                                />
                                {errors.name && <p className="text-sm text-destructive">{errors.name}</p>}
                            </div>
                            <div className="grid gap-4 sm:grid-cols-3">
                                <div className="space-y-2">
                                    <Label>Level</Label>
                                    <Select value={level} onValueChange={setLevel}>
                                        <SelectTrigger className="w-full capitalize">
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {LEVELS.map((value) => (
                                                <SelectItem key={value} value={value} className="capitalize">
                                                    {value}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                    <input type="hidden" name="level" value={level} />
                                    {errors.level && <p className="text-sm text-destructive">{errors.level}</p>}
                                </div>
                                <div className="space-y-2">
                                    <Label htmlFor="rule-threshold">Threshold</Label>
                                    <Input
                                        id="rule-threshold"
                                        name="threshold_count"
                                        type="number"
                                        min={1}
                                        defaultValue={rule?.threshold_count ?? 10}
                                        required
                                    />
                                    {errors.threshold_count && (
                                        <p className="text-sm text-destructive">{errors.threshold_count}</p>
                                    )}
                                </div>
                                <div className="space-y-2">
                                    <Label htmlFor="rule-window">Window (min)</Label>
                                    <Input
                                        id="rule-window"
                                        name="window_minutes"
                                        type="number"
                                        min={1}
                                        max={1440}
                                        defaultValue={rule?.window_minutes ?? 5}
                                        required
                                    />
                                    {errors.window_minutes && (
                                        <p className="text-sm text-destructive">{errors.window_minutes}</p>
                                    )}
                                </div>
                            </div>
                            <div className="space-y-2">
                                <Label>Send alerts to</Label>
                                {integrations.length === 0 && !legacy ? (
                                    <p className="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
                                        You have no integrations yet.{' '}
                                        <Link href="/integrations" className="font-medium text-foreground underline">
                                            Create one
                                        </Link>{' '}
                                        (Slack, email or webhook) and come back.
                                    </p>
                                ) : (
                                    <Select
                                        value={integrationId || NONE}
                                        onValueChange={(v) => setIntegrationId(v === NONE ? '' : v)}
                                    >
                                        <SelectTrigger className="w-full">
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {legacy && (
                                                <SelectItem value={NONE}>
                                                    Current destination ({CHANNEL_LABELS[legacy.channel]})
                                                </SelectItem>
                                            )}
                                            {integrations.map((integration) => (
                                                <SelectItem key={integration.id} value={String(integration.id)}>
                                                    {integration.name} · {CHANNEL_LABELS[integration.channel]}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                )}
                                {integrationId && <input type="hidden" name="integration_id" value={integrationId} />}
                                {!integrationId && legacy && (
                                    <>
                                        <input type="hidden" name="channel" value={legacy.channel} />
                                        {legacy.webhook_url && (
                                            <input type="hidden" name="webhook_url" value={legacy.webhook_url} />
                                        )}
                                        {legacy.email && <input type="hidden" name="email" value={legacy.email} />}
                                    </>
                                )}
                                {(errors.integration_id || errors.webhook_url || errors.email) && (
                                    <p className="text-sm text-destructive">
                                        {errors.integration_id ?? errors.webhook_url ?? errors.email}
                                    </p>
                                )}
                            </div>
                            <div className="flex items-center justify-between rounded-lg border p-3">
                                <Label htmlFor="rule-enabled">Enabled</Label>
                                <Switch
                                    id="rule-enabled"
                                    name="is_enabled"
                                    value="1"
                                    defaultChecked={rule?.is_enabled ?? true}
                                />
                            </div>
                            <DialogFooter>
                                <Button type="submit" disabled={processing}>
                                    {rule ? 'Save rule' : 'Create rule'}
                                </Button>
                            </DialogFooter>
                        </>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
