import type { LucideIcon } from 'lucide-react';

import { Card, CardContent } from '@/components/ui/card';
import { cn } from '@/lib/utils';

interface Props {
    label: string;
    value: string;
    hint?: string;
    icon: LucideIcon;
    tone?: 'default' | 'danger' | 'warning';
}

export function StatCard({ label, value, hint, icon: Icon, tone = 'default' }: Props) {
    return (
        <Card>
            <CardContent className="flex items-start justify-between gap-4">
                <div className="space-y-1">
                    <p className="text-sm text-muted-foreground">{label}</p>
                    <p className="text-3xl font-semibold tracking-tight tabular-nums">{value}</p>
                    {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
                </div>
                <div
                    className={cn(
                        'rounded-lg p-2.5',
                        tone === 'default' && 'bg-muted text-muted-foreground',
                        tone === 'danger' && 'bg-red-500/10 text-red-600 dark:text-red-400',
                        tone === 'warning' && 'bg-amber-500/10 text-amber-600 dark:text-amber-400',
                    )}
                >
                    <Icon className="size-5" />
                </div>
            </CardContent>
        </Card>
    );
}
