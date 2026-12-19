import { Head, router } from '@inertiajs/react';
import { Hash, Mail, Pencil, Plus, Send, Trash2, Webhook } from 'lucide-react';

import { ConfirmButton } from '@/components/confirm-button';
import { IntegrationDialog } from '@/components/integration-dialog';
import { PageHeader } from '@/components/page-header';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { withAppLayout } from '@/layouts/app-layout';
import { CHANNEL_LABELS, type Integration } from '@/types';

const ICONS = { webhook: Webhook, slack: Hash, email: Mail };

export default function IntegrationsIndex({ integrations }: { integrations: Integration[] }) {
    const toggle = (integration: Integration) =>
        router.put(
            `/integrations/${integration.id}`,
            { ...integration, is_enabled: !integration.is_enabled },
            { preserveScroll: true },
        );

    return (
        <>
            <Head title="Integrations" />
            <PageHeader title="Integrations" description="Where Tailhark sends your alerts: Slack, email or a webhook.">
                <IntegrationDialog>
                    <Button>
                        <Plus className="size-4" /> New integration
                    </Button>
                </IntegrationDialog>
            </PageHeader>

            <Card>
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Integration</TableHead>
                                <TableHead>Destination</TableHead>
                                <TableHead>Used by</TableHead>
                                <TableHead>Enabled</TableHead>
                                <TableHead className="text-right">Actions</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {integrations.length === 0 && (
                                <TableRow>
                                    <TableCell colSpan={5} className="h-28 text-center text-muted-foreground">
                                        No integrations yet. Add one, then pick it in an alert rule.
                                    </TableCell>
                                </TableRow>
                            )}
                            {integrations.map((integration) => {
                                const Icon = ICONS[integration.channel];

                                return (
                                    <TableRow key={integration.id}>
                                        <TableCell>
                                            <span className="flex items-center gap-2 font-medium">
                                                <Icon className="size-4 text-muted-foreground" />
                                                {integration.name}
                                            </span>
                                            <p className="text-xs text-muted-foreground">
                                                {CHANNEL_LABELS[integration.channel]}
                                            </p>
                                        </TableCell>
                                        <TableCell className="max-w-xs truncate font-mono text-xs text-muted-foreground">
                                            {integration.channel === 'email'
                                                ? integration.email
                                                : integration.webhook_url}
                                        </TableCell>
                                        <TableCell>
                                            <Badge variant="outline">
                                                {integration.rules_count}{' '}
                                                {integration.rules_count === 1 ? 'rule' : 'rules'}
                                            </Badge>
                                        </TableCell>
                                        <TableCell>
                                            <Switch
                                                checked={integration.is_enabled}
                                                onCheckedChange={() => toggle(integration)}
                                                aria-label={`Toggle ${integration.name}`}
                                            />
                                        </TableCell>
                                        <TableCell className="text-right">
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                onClick={() =>
                                                    router.post(
                                                        `/integrations/${integration.id}/test`,
                                                        {},
                                                        { preserveScroll: true },
                                                    )
                                                }
                                            >
                                                <Send className="size-4" /> Test
                                            </Button>
                                            <IntegrationDialog integration={integration}>
                                                <Button variant="ghost" size="icon" aria-label="Edit integration">
                                                    <Pencil className="size-4" />
                                                </Button>
                                            </IntegrationDialog>
                                            <ConfirmButton
                                                title="Delete integration?"
                                                description={`"${integration.name}" will be removed. Rules that use it must be reassigned first.`}
                                                actionLabel="Delete"
                                                destructive
                                                onConfirm={() =>
                                                    router.delete(`/integrations/${integration.id}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                            >
                                                <Button variant="ghost" size="icon" aria-label="Delete integration">
                                                    <Trash2 className="size-4" />
                                                </Button>
                                            </ConfirmButton>
                                        </TableCell>
                                    </TableRow>
                                );
                            })}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </>
    );
}

IntegrationsIndex.layout = withAppLayout;
