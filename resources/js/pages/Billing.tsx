import { Head, router, usePage } from '@inertiajs/react';
import { AlertTriangle, Database, FolderKanban, History } from 'lucide-react';
import { useEffect } from 'react';
import { toast } from 'sonner';

import { PageHeader } from '@/components/page-header';
import { PlanGrid } from '@/components/plan-grid';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { withAppLayout } from '@/layouts/app-layout';
import { formatNumber } from '@/lib/format';
import { cn } from '@/lib/utils';
import type { Plan } from '@/types';

interface Subscription {
    purchasable: string[];
    has_subscription: boolean;
    can_manage: boolean;
    status: string | null;
}

interface Props {
    current: Plan;
    subscription: Subscription;
    usage: { projects: number; events_today: number };
    plans: Plan[];
}

function Meter({
    label,
    icon: Icon,
    used,
    limit,
}: {
    label: string;
    icon: typeof Database;
    used: number;
    limit: number | null;
}) {
    const ratio = limit ? Math.min(used / limit, 1) : 0;

    return (
        <Card>
            <CardContent className="space-y-3">
                <div className="flex items-center justify-between text-sm text-muted-foreground">
                    {label}
                    <Icon className="size-4" />
                </div>
                <p className="text-2xl font-semibold tabular-nums">
                    {formatNumber(used)}
                    <span className="text-base font-normal text-muted-foreground">
                        {' '}
                        / {limit === null ? 'unlimited' : formatNumber(limit)}
                    </span>
                </p>
                {limit !== null && (
                    <div className="h-1.5 overflow-hidden rounded-full bg-muted">
                        <div
                            className={cn('h-full rounded-full', ratio >= 0.9 ? 'bg-destructive' : 'bg-primary')}
                            style={{ width: `${ratio * 100}%` }}
                        />
                    </div>
                )}
            </CardContent>
        </Card>
    );
}

const RELOAD = ['current', 'usage', 'subscription'];
const CHECK_EVERY_MS = 2000;
const CHECKS = 8;

function BillingPage({ current, usage, plans, subscription }: Props) {
    const { url } = usePage();
    const returnedFromCheckout = new URLSearchParams(url.split('?')[1]).get('checkout');

    // Stripe confirms the payment to the server a moment after the user comes back, so look again for a few seconds.
    useEffect(() => {
        if (returnedFromCheckout === 'cancelled') toast('Checkout cancelled. You were not charged.');
        if (returnedFromCheckout !== 'success') return;

        toast.success('Thanks! Your plan updates in a few seconds.');
        let checks = 0;
        const timer = window.setInterval(() => {
            router.reload({ only: RELOAD });
            if (++checks >= CHECKS) window.clearInterval(timer);
        }, CHECK_EVERY_MS);

        return () => window.clearInterval(timer);
    }, [returnedFromCheckout]);

    const manage = () => router.post('/billing/portal');

    return (
        <>
            <Head title="Plan & usage" />
            <PageHeader
                title="Plan & usage"
                description={`You are on the ${current.name} plan. Event usage resets every day at midnight UTC.`}
            >
                {subscription.can_manage && (
                    <Button variant="outline" onClick={manage}>
                        Manage subscription
                    </Button>
                )}
            </PageHeader>

            {subscription.status === 'past_due' && (
                <div className="flex items-start gap-3 rounded-lg border border-amber-500/40 bg-amber-500/5 p-4 text-sm">
                    <AlertTriangle className="mt-0.5 size-4 shrink-0 text-amber-600 dark:text-amber-400" />
                    <p>
                        Your last payment failed. Update your card to keep the {current.name} plan.{' '}
                        <button type="button" onClick={manage} className="font-medium underline underline-offset-4">
                            Update payment method
                        </button>
                    </p>
                </div>
            )}

            <div className="grid gap-4 md:grid-cols-3">
                <Meter label="Events today" icon={Database} used={usage.events_today} limit={current.events_per_day} />
                <Meter label="Projects" icon={FolderKanban} used={usage.projects} limit={current.max_projects} />
                <Card>
                    <CardContent className="space-y-3">
                        <div className="flex items-center justify-between text-sm text-muted-foreground">
                            Retention <History className="size-4" />
                        </div>
                        <p className="text-2xl font-semibold tabular-nums">{current.retention_days} days</p>
                        <p className="text-xs text-muted-foreground">Older logs are deleted every night.</p>
                    </CardContent>
                </Card>
            </div>

            <PlanGrid
                plans={plans}
                current={current.key}
                action={(plan) => {
                    if (plan.key === current.key) {
                        return (
                            <Button variant="outline" className="w-full" disabled>
                                Your plan
                            </Button>
                        );
                    }
                    if (subscription.has_subscription) {
                        return (
                            <Button variant="outline" className="w-full" onClick={manage}>
                                Change in billing portal
                            </Button>
                        );
                    }
                    if (subscription.purchasable.includes(plan.key)) {
                        return (
                            <Button
                                variant={plan.key === 'pro' ? 'default' : 'outline'}
                                className="w-full"
                                onClick={() => router.post(`/billing/checkout/${plan.key}`)}
                            >
                                Upgrade to {plan.name}
                            </Button>
                        );
                    }

                    return (
                        <Button variant="outline" className="w-full" disabled>
                            {plan.price_usd === 0 ? 'Free forever' : 'Upgrades coming soon'}
                        </Button>
                    );
                }}
            />
        </>
    );
}

BillingPage.layout = withAppLayout;

export default BillingPage;
