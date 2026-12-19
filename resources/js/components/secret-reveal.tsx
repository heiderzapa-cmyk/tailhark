import { Check, Copy, KeyRound } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

/** Shows a secret that is stored hashed, so this is the only time it can be copied. */
export function SecretReveal({ title, secret }: { title: string; secret: string }) {
    const [copied, setCopied] = useState(false);

    const copy = async () => {
        await navigator.clipboard.writeText(secret);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    };

    return (
        <Card className="border-amber-500/40 bg-amber-500/5">
            <CardHeader>
                <CardTitle className="flex items-center gap-2">
                    <KeyRound className="size-4" /> {title}
                </CardTitle>
                <CardDescription>
                    Copy it now. For security it is stored hashed and will not be shown again.
                </CardDescription>
            </CardHeader>
            <CardContent className="flex items-center gap-2">
                <code className="flex-1 overflow-x-auto rounded-md border bg-background px-3 py-2 font-mono text-sm">
                    {secret}
                </code>
                <Button variant="outline" size="icon" onClick={copy} aria-label={`Copy ${title}`}>
                    {copied ? <Check className="size-4" /> : <Copy className="size-4" />}
                </Button>
            </CardContent>
        </Card>
    );
}
