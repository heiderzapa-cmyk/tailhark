import { cn } from '@/lib/utils';

export function LogoMark({ className }: { className?: string }) {
    return (
        <svg viewBox="0 0 32 32" className={cn('size-8 shrink-0', className)} aria-hidden="true">
            <defs>
                <linearGradient id="lp-mark" x1="0" y1="0" x2="1" y2="1">
                    <stop offset="0" stopColor="#7a6cf0" />
                    <stop offset="1" stopColor="#4a38d8" />
                </linearGradient>
            </defs>
            <rect width="32" height="32" rx="8" fill="url(#lp-mark)" />
            <path
                d="M5 17h5l3-8 5 14 3-6h6"
                fill="none"
                stroke="#fff"
                strokeWidth="2.6"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export function Logo({
    className,
    markClassName,
    accentClassName = 'text-primary',
}: {
    className?: string;
    markClassName?: string;
    accentClassName?: string;
}) {
    return (
        <span className={cn('inline-flex items-center gap-2.5 font-semibold tracking-tight', className)}>
            <LogoMark className={markClassName} />
            <span>
                Tail<span className={accentClassName}>hark</span>
            </span>
        </span>
    );
}
