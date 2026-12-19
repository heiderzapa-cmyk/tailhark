import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Logo } from '@/components/logo';
import { ThemeProvider } from '@/lib/theme';

const sample = [
    { level: 'info', text: 'order.created  id=8841', color: 'bg-sky-400' },
    { level: 'warn', text: 'payment.retry  attempt=2', color: 'bg-amber-400' },
    { level: 'error', text: 'invoice.failed  PDO timeout', color: 'bg-rose-400' },
    { level: 'info', text: 'queue.drained  jobs=312', color: 'bg-sky-400' },
];

export function AuthLayout({
    title,
    description,
    heading,
    children,
}: {
    title: string;
    description: string;
    heading: string;
    children: ReactNode;
}) {
    return (
        <ThemeProvider>
            <Head title={title} />
            <div className="grid min-h-screen lg:grid-cols-[1.05fr_1fr]">
                <aside className="relative hidden flex-col justify-between overflow-hidden bg-brand-ink p-12 text-white lg:flex">
                    <div className="pointer-events-none absolute -top-32 -left-24 size-[28rem] rounded-full bg-primary/40 blur-[110px]" />
                    <div className="pointer-events-none absolute -right-32 bottom-0 size-[24rem] rounded-full bg-sky-500/20 blur-[110px]" />
                    <Logo className="relative text-lg text-white" accentClassName="text-[oklch(0.78_0.14_277)]" />
                    <div className="relative max-w-md space-y-8">
                        <h2 className="font-serif text-5xl leading-[1.05] tracking-tight">{heading}</h2>
                        <div className="space-y-2 rounded-xl border border-white/10 bg-white/5 p-4 font-mono text-xs backdrop-blur">
                            {sample.map((row) => (
                                <div key={row.text} className="flex items-center gap-3 text-white/70">
                                    <span className={`size-1.5 rounded-full ${row.color}`} />
                                    <span className="w-9 uppercase text-white/40">{row.level}</span>
                                    <span>{row.text}</span>
                                </div>
                            ))}
                        </div>
                    </div>
                    <p className="relative text-sm text-white/50">Logs in. Signal out.</p>
                </aside>

                <main className="flex items-center justify-center p-6">
                    <div className="w-full max-w-sm space-y-8">
                        <Logo className="text-lg lg:hidden" />
                        <div className="space-y-1.5">
                            <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                            <p className="text-sm text-muted-foreground">{description}</p>
                        </div>
                        {children}
                    </div>
                </main>
            </div>
        </ThemeProvider>
    );
}
