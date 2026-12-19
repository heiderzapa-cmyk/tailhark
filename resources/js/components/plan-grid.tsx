import { Check } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/badge';
import { formatNumber } from '@/lib/format';
import { cn } from '@/lib/utils';
import { CHANNEL_LABELS, type Plan } from '@/types';

export const planFeatures = (plan: Plan) => [
    plan.max_projects === null
        ? 'Unlimited projects'
        : `${plan.max_projects} ${plan.max_projects === 1 ? 'project' : 'projects'}`,
    `${formatNumber(plan.events_per_day)} events per day`,
    `${plan.retention_days} days of retention`,
    `Alerts by ${plan.channels.map((channel) => CHANNEL_LABELS[channel].replace(' (JSON)', '').toLowerCase()).join(', ')}`,
    'API access and MCP server',
];

/** The plans side by side. `action` renders the call to action of each one. */
export function PlanGrid({
    plans,
    current,
    highlight = 'pro',
    action,
}: {
    plans: Plan[];
    current?: string;
    highlight?: string;
    action: (plan: Plan) => ReactNode;
}) {
    return (
        <div className="grid gap-4 md:grid-cols-3">
            {plans.map((plan) => {
                const featured = plan.key === highlight;

                return (
                    <div
                        key={plan.key}
                        className={cn(
                            'flex flex-col rounded-xl border bg-card p-6',
                            featured && 'border-primary shadow-lg shadow-primary/10 ring-1 ring-primary',
                        )}
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-lg font-semibold">{plan.name}</h3>
                            {current === plan.key ? (
                                <Badge>Current plan</Badge>
                            ) : (
                                featured && <Badge variant="secondary">Popular</Badge>
                            )}
                        </div>
                        <p className="mt-4 flex items-baseline gap-1">
                            <span className="font-serif text-5xl tracking-tight">${plan.price_usd}</span>
                            <span className="text-sm text-muted-foreground">/ month</span>
                        </p>
                        <ul className="mt-6 flex-1 space-y-3 text-sm">
                            {planFeatures(plan).map((feature) => (
                                <li key={feature} className="flex gap-2.5">
                                    <Check className="mt-0.5 size-4 shrink-0 text-primary" />
                                    {feature}
                                </li>
                            ))}
                        </ul>
                        <div className="mt-8">{action(plan)}</div>
                    </div>
                );
            })}
        </div>
    );
}
