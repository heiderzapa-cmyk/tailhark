import { Form } from '@inertiajs/react';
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
import { CHANNEL_LABELS, CHANNELS, type Channel, type Integration } from '@/types';

interface Props {
    integration?: Integration;
    children: ReactNode;
}

const HINTS: Record<Channel, string> = {
    webhook: 'Tailhark sends a JSON POST with the rule, project, level and count.',
    slack: 'Create an Incoming Webhook in your Slack workspace and paste its URL.',
    email: 'Alerts arrive as an email with a link to the project.',
};

export function IntegrationDialog({ integration, children }: Props) {
    const [open, setOpen] = useState(false);
    const [channel, setChannel] = useState<Channel>(integration?.channel ?? 'slack');

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{children}</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{integration ? 'Edit integration' : 'New integration'}</DialogTitle>
                    <DialogDescription>
                        A place to receive alerts. Any alert rule can send its alerts here.
                    </DialogDescription>
                </DialogHeader>
                <Form
                    action={integration ? `/integrations/${integration.id}` : '/integrations'}
                    method={integration ? 'put' : 'post'}
                    onSuccess={() => setOpen(false)}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="space-y-2">
                                <Label htmlFor="integration-name">Name</Label>
                                <Input
                                    id="integration-name"
                                    name="name"
                                    defaultValue={integration?.name}
                                    placeholder="#alerts on Slack"
                                    required
                                />
                                {errors.name && <p className="text-sm text-destructive">{errors.name}</p>}
                            </div>
                            <div className="space-y-2">
                                <Label>Type</Label>
                                <Select value={channel} onValueChange={(value) => setChannel(value as Channel)}>
                                    <SelectTrigger className="w-full">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {CHANNELS.map((value) => (
                                            <SelectItem key={value} value={value}>
                                                {CHANNEL_LABELS[value]}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                                <input type="hidden" name="channel" value={channel} />
                                <p className="text-xs text-muted-foreground">{HINTS[channel]}</p>
                                {errors.channel && <p className="text-sm text-destructive">{errors.channel}</p>}
                            </div>
                            {channel === 'email' ? (
                                <div className="space-y-2" key="email">
                                    <Label htmlFor="integration-email">Email address</Label>
                                    <Input
                                        id="integration-email"
                                        name="email"
                                        type="email"
                                        defaultValue={integration?.email ?? ''}
                                        placeholder="oncall@example.com"
                                        required
                                    />
                                    {errors.email && <p className="text-sm text-destructive">{errors.email}</p>}
                                </div>
                            ) : (
                                <div className="space-y-2" key="url">
                                    <Label htmlFor="integration-url">
                                        {channel === 'slack' ? 'Slack incoming webhook URL' : 'Webhook URL'}
                                    </Label>
                                    <Input
                                        id="integration-url"
                                        name="webhook_url"
                                        type="url"
                                        defaultValue={integration?.webhook_url ?? ''}
                                        placeholder={
                                            channel === 'slack'
                                                ? 'https://hooks.slack.com/services/…'
                                                : 'https://hooks.example.com/…'
                                        }
                                        required
                                    />
                                    {errors.webhook_url && (
                                        <p className="text-sm text-destructive">{errors.webhook_url}</p>
                                    )}
                                </div>
                            )}
                            <div className="flex items-center justify-between rounded-lg border p-3">
                                <Label htmlFor="integration-enabled">Enabled</Label>
                                <Switch
                                    id="integration-enabled"
                                    name="is_enabled"
                                    value="1"
                                    defaultChecked={integration?.is_enabled ?? true}
                                />
                            </div>
                            <DialogFooter>
                                <Button type="submit" disabled={processing}>
                                    {integration ? 'Save integration' : 'Create integration'}
                                </Button>
                            </DialogFooter>
                        </>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
