import { Head, Link, usePage } from '@inertiajs/react';
import { ArrowRight, Bell, Gauge, KeyRound, PlugZap, ShieldCheck, Zap } from 'lucide-react';

import { PlanGrid } from '@/components/plan-grid';
import { SiteFooter, SiteHeader } from '@/components/site-header';
import { Button } from '@/components/ui/button';
import { ThemeProvider } from '@/lib/theme';
import type { Plan, SharedProps } from '@/types';

const features = [
    {
        icon: Zap,
        title: 'One call to ingest',
        text: 'POST your events with a project key. Batches, levels and structured context are accepted as they are.',
    },
    {
        icon: Gauge,
        title: 'A monitor that is live',
        text: 'New logs and error spikes appear in seconds over WebSockets. No refreshing, no polling.',
    },
    {
        icon: Bell,
        title: 'Alerts that reach you',
        text: 'Define a threshold per project and route it to Slack, email or any webhook.',
    },
    {
        icon: PlugZap,
        title: 'Laravel in two env vars',
        text: 'The tailhark/laravel package hooks into your default log channel. Nothing else to configure.',
    },
    {
        icon: ShieldCheck,
        title: 'Sensitive data stays out',
        text: 'Passwords, tokens and API keys are redacted before a log ever leaves your application.',
    },
    {
        icon: KeyRound,
        title: 'Keys per project',
        text: 'Every project gets its own key, shown once. Rotate or pause a project whenever you need.',
    },
];

const steps = [
    { n: '01', title: 'Create a project', text: 'Get an API key in a few seconds.' },
    { n: '02', title: 'Send your logs', text: 'Install the package or call the API from any language.' },
    { n: '03', title: 'Watch and get alerted', text: 'Follow the live monitor and let rules page you.' },
];

const rows = [
    ['info', 'order.created', 'id=8841', 'bg-sky-400'],
    ['warn', 'payment.retry', 'attempt=2', 'bg-amber-400'],
    ['error', 'invoice.failed', 'PDO timeout after 5s', 'bg-rose-400'],
    ['info', 'queue.drained', 'jobs=312', 'bg-sky-400'],
    ['error', 'webhook.rejected', 'status=502', 'bg-rose-400'],
];

export default function Welcome({ plans }: { plans: Plan[] }) {
    const { auth, name } = usePage<SharedProps>().props;
    const cta = auth.user
        ? { href: '/dashboard', label: 'Open monitor' }
        : { href: '/register', label: 'Start for free' };

    return (
        <ThemeProvider>
            <Head title={`${name} — Logs in. Signal out.`} />
            <div className="relative overflow-hidden">
                <div className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-[40rem] bg-[radial-gradient(60%_60%_at_50%_0%,oklch(0.7_0.15_277/0.22),transparent)]" />
                <SiteHeader />

                <section className="mx-auto max-w-6xl px-6 pt-20 pb-24 text-center">
                    <p className="mx-auto mb-6 inline-flex items-center gap-2 rounded-full border bg-card px-3 py-1 text-xs font-medium text-muted-foreground">
                        <span className="size-1.5 rounded-full bg-success" /> Real-time log monitoring
                    </p>
                    <h1 className="mx-auto max-w-3xl font-serif text-5xl leading-[1.05] tracking-tight sm:text-7xl">
                        Logs in. <span className="text-primary italic">Signal</span> out.
                    </h1>
                    <p className="mx-auto mt-6 max-w-xl text-lg text-muted-foreground">
                        Send your application logs with one API call, watch them live and get alerted on Slack or email
                        before your users notice.
                    </p>
                    <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
                        <Button size="lg" asChild>
                            <Link href={cta.href}>
                                {cta.label}
                                <ArrowRight className="size-4" />
                            </Link>
                        </Button>
                        <code className="rounded-lg border bg-card px-4 py-2.5 font-mono text-sm text-muted-foreground">
                            composer require tailhark/laravel
                        </code>
                    </div>

                    <div className="mx-auto mt-16 max-w-3xl overflow-hidden rounded-xl border bg-brand-ink text-left shadow-2xl shadow-primary/20">
                        <div className="flex items-center gap-2 border-b border-white/10 px-4 py-3">
                            <span className="size-2.5 rounded-full bg-white/15" />
                            <span className="size-2.5 rounded-full bg-white/15" />
                            <span className="size-2.5 rounded-full bg-white/15" />
                            <span className="ml-3 text-xs text-white/40">billing-api · production</span>
                            <span className="ml-auto flex items-center gap-1.5 text-xs text-emerald-400">
                                <span className="size-1.5 animate-pulse rounded-full bg-emerald-400" /> Live
                            </span>
                        </div>
                        <div className="space-y-2.5 p-5 font-mono text-[13px]">
                            {rows.map(([level, event, detail, dot]) => (
                                <div key={event} className="flex items-center gap-4 text-white/75">
                                    <span className={`size-1.5 shrink-0 rounded-full ${dot}`} />
                                    <span className="w-11 shrink-0 text-xs text-white/35 uppercase">{level}</span>
                                    <span className="text-white">{event}</span>
                                    <span className="truncate text-white/45">{detail}</span>
                                </div>
                            ))}
                        </div>
                    </div>
                </section>

                <section className="mx-auto max-w-6xl px-6 py-20">
                    <h2 className="max-w-xl font-serif text-4xl tracking-tight">
                        Everything you need to trust your logs.
                    </h2>
                    <div className="mt-12 grid gap-px overflow-hidden rounded-xl border bg-border sm:grid-cols-2 lg:grid-cols-3">
                        {features.map(({ icon: Icon, title, text }) => (
                            <div key={title} className="space-y-3 bg-card p-7">
                                <div className="inline-flex rounded-lg bg-accent p-2.5 text-accent-foreground">
                                    <Icon className="size-5" />
                                </div>
                                <h3 className="font-semibold">{title}</h3>
                                <p className="text-sm leading-relaxed text-muted-foreground">{text}</p>
                            </div>
                        ))}
                    </div>
                </section>

                <section className="mx-auto max-w-6xl px-6 py-20">
                    <h2 className="font-serif text-4xl tracking-tight">Up and running in minutes.</h2>
                    <div className="mt-12 grid gap-10 sm:grid-cols-3">
                        {steps.map(({ n, title, text }) => (
                            <div key={n} className="space-y-2 border-t pt-5">
                                <span className="font-mono text-sm text-primary">{n}</span>
                                <h3 className="text-lg font-semibold">{title}</h3>
                                <p className="text-sm text-muted-foreground">{text}</p>
                            </div>
                        ))}
                    </div>
                </section>

                <section id="pricing" className="mx-auto max-w-6xl scroll-mt-8 px-6 py-20">
                    <h2 className="font-serif text-4xl tracking-tight">Simple plans that grow with you.</h2>
                    <p className="mt-3 max-w-xl text-muted-foreground">
                        Start free and move up when your traffic does. Every plan includes the API and the MCP server.
                    </p>
                    <div className="mt-12">
                        <PlanGrid
                            plans={plans}
                            action={(plan) => (
                                <Button variant={plan.key === 'pro' ? 'default' : 'outline'} className="w-full" asChild>
                                    <Link href={auth.user ? '/billing' : '/register'}>
                                        {plan.price_usd === 0 ? 'Start for free' : `Choose ${plan.name}`}
                                    </Link>
                                </Button>
                            )}
                        />
                    </div>
                </section>

                <section className="mx-auto max-w-6xl px-6 pb-24">
                    <div className="relative overflow-hidden rounded-2xl bg-brand-ink px-8 py-16 text-center text-white">
                        <div className="pointer-events-none absolute -top-24 left-1/2 size-[26rem] -translate-x-1/2 rounded-full bg-primary/40 blur-[100px]" />
                        <h2 className="relative font-serif text-4xl tracking-tight sm:text-5xl">
                            Hear your application before it breaks.
                        </h2>
                        <Button size="lg" className="relative mt-8" asChild>
                            <Link href={cta.href}>
                                {cta.label}
                                <ArrowRight className="size-4" />
                            </Link>
                        </Button>
                    </div>
                </section>

                <SiteFooter />
            </div>
        </ThemeProvider>
    );
}
