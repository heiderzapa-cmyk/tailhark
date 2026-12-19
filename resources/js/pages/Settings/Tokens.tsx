import { Form, Head, router, usePage } from '@inertiajs/react';
import { Trash2 } from 'lucide-react';

import { ConfirmButton } from '@/components/confirm-button';
import { PageHeader } from '@/components/page-header';
import { SecretReveal } from '@/components/secret-reveal';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { withAppLayout } from '@/layouts/app-layout';
import type { ApiToken } from '@/types';

function TokensPage({ tokens }: { tokens: ApiToken[] }) {
    const page = usePage() as unknown as { flash?: Record<string, unknown> };
    const token = typeof page.flash?.api_token === 'string' ? page.flash.api_token : null;

    return (
        <>
            <Head title="API tokens" />
            <PageHeader
                title="API tokens"
                description="Personal tokens that read your data through the API, for scripts and AI assistants through the MCP server."
            />

            {token && <SecretReveal title="Your new token" secret={token} />}

            <Card>
                <CardHeader>
                    <CardTitle>Create a token</CardTitle>
                    <CardDescription>Tokens are read-only. Name it after where you will use it.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/settings/tokens" method="post" resetOnSuccess className="flex items-start gap-3">
                        {({ errors, processing }) => (
                            <>
                                <div className="max-w-sm flex-1 space-y-2">
                                    <Label htmlFor="name" className="sr-only">
                                        Name
                                    </Label>
                                    <Input id="name" name="name" placeholder="Claude Desktop" required />
                                    {errors.name && <p className="text-sm text-destructive">{errors.name}</p>}
                                </div>
                                <Button type="submit" disabled={processing}>
                                    Create token
                                </Button>
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>

            <Card>
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Name</TableHead>
                                <TableHead>Last used</TableHead>
                                <TableHead>Created</TableHead>
                                <TableHead className="text-right">Actions</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {tokens.length === 0 && (
                                <TableRow>
                                    <TableCell colSpan={4} className="h-24 text-center text-muted-foreground">
                                        No tokens yet.
                                    </TableCell>
                                </TableRow>
                            )}
                            {tokens.map((item) => (
                                <TableRow key={item.id}>
                                    <TableCell className="font-medium">{item.name}</TableCell>
                                    <TableCell className="text-muted-foreground">
                                        {item.last_used_at ? new Date(item.last_used_at).toLocaleString() : 'Never'}
                                    </TableCell>
                                    <TableCell className="text-muted-foreground">
                                        {new Date(item.created_at).toLocaleDateString()}
                                    </TableCell>
                                    <TableCell className="text-right">
                                        <ConfirmButton
                                            title="Revoke this token?"
                                            description={`Anything using "${item.name}" stops working immediately.`}
                                            actionLabel="Revoke"
                                            destructive
                                            onConfirm={() => router.delete(`/settings/tokens/${item.id}`)}
                                        >
                                            <Button variant="ghost" size="icon" aria-label={`Revoke ${item.name}`}>
                                                <Trash2 className="size-4 text-destructive" />
                                            </Button>
                                        </ConfirmButton>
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

TokensPage.layout = withAppLayout;

export default TokensPage;
