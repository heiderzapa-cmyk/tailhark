import { Link, router, usePage } from '@inertiajs/react';
import {
    Activity,
    CreditCard,
    FolderKanban,
    KeyRound,
    LayoutDashboard,
    LogOut,
    Moon,
    Plug,
    ScrollText,
    Sun,
} from 'lucide-react';
import { type ReactNode, useEffect } from 'react';
import { toast } from 'sonner';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Logo } from '@/components/logo';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { ThemeProvider, useTheme } from '@/lib/theme';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

const nav = [
    { href: '/dashboard', label: 'Monitor', icon: LayoutDashboard },
    { href: '/logs', label: 'Logs', icon: ScrollText },
    { href: '/projects', label: 'Projects', icon: FolderKanban },
    { href: '/integrations', label: 'Integrations', icon: Plug },
];

const account = [
    { href: '/settings/tokens', label: 'API tokens', icon: KeyRound },
    { href: '/billing', label: 'Plan & usage', icon: CreditCard },
];

function NavList({ items, url }: { items: typeof nav; url: string }) {
    return (
        <div className="space-y-1">
            {items.map(({ href, label, icon: Icon }) => {
                const active = url === href || url.startsWith(`${href}/`) || url.startsWith(`${href}?`);

                return (
                    <Link
                        key={href}
                        href={href}
                        className={cn(
                            'flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors',
                            active
                                ? 'bg-accent text-accent-foreground'
                                : 'text-muted-foreground hover:bg-accent/60 hover:text-accent-foreground',
                        )}
                    >
                        <Icon className="size-4" />
                        {label}
                    </Link>
                );
            })}
        </div>
    );
}

function ThemeToggle() {
    const { theme, setTheme } = useTheme();

    return (
        <Button
            variant="ghost"
            size="icon"
            aria-label="Toggle theme"
            onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}
        >
            <Sun className="size-4 dark:hidden" />
            <Moon className="hidden size-4 dark:block" />
        </Button>
    );
}

function Shell({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { url, props } = page;
    const user = props.auth.user;
    const flash = (page as { flash?: Record<string, unknown> }).flash;

    useEffect(() => {
        if (typeof flash?.toast === 'string') toast.success(flash.toast);
        if (typeof flash?.toast_error === 'string') toast.error(flash.toast_error);
    }, [flash]);

    const initials = (user?.name ?? '?')
        .split(' ')
        .map((part) => part[0])
        .slice(0, 2)
        .join('')
        .toUpperCase();

    return (
        <div className="flex min-h-screen">
            <aside className="sticky top-0 hidden h-screen w-60 shrink-0 flex-col border-r bg-card md:flex">
                <div className="flex h-16 items-center gap-2 border-b px-5">
                    <Link href="/dashboard">
                        <Logo markClassName="size-7" />
                    </Link>
                </div>
                <nav className="flex-1 space-y-6 p-3">
                    <NavList items={nav} url={url} />
                    <div className="space-y-1">
                        <p className="px-3 text-xs font-medium tracking-wide text-muted-foreground uppercase">
                            Account
                        </p>
                        <NavList items={account} url={url} />
                    </div>
                </nav>
                <Link
                    href="/billing"
                    className="flex items-center justify-between border-t p-4 text-xs text-muted-foreground hover:bg-accent/50"
                >
                    <span className="flex items-center gap-2">
                        <Activity className="size-3.5 text-emerald-500" />
                        Ingesting logs
                    </span>
                    <span className="rounded-full border px-2 py-0.5 font-medium capitalize">{user?.plan}</span>
                </Link>
            </aside>

            <div className="flex min-w-0 flex-1 flex-col">
                <header className="sticky top-0 z-10 flex h-16 items-center justify-between gap-4 border-b bg-background/80 px-4 backdrop-blur md:px-8">
                    <nav className="flex gap-1 md:hidden">
                        {[...nav, ...account].map(({ href, label, icon: Icon }) => (
                            <Button key={href} variant="ghost" size="icon" asChild aria-label={label}>
                                <Link href={href}>
                                    <Icon className="size-4" />
                                </Link>
                            </Button>
                        ))}
                    </nav>
                    <div className="ml-auto flex items-center gap-1">
                        <ThemeToggle />
                        <DropdownMenu>
                            <DropdownMenuTrigger asChild>
                                <Button variant="ghost" className="gap-2 px-2">
                                    <Avatar className="size-7">
                                        <AvatarFallback className="text-xs">{initials}</AvatarFallback>
                                    </Avatar>
                                    <span className="hidden text-sm sm:inline">{user?.name}</span>
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end" className="w-56">
                                <DropdownMenuLabel className="font-normal">
                                    <p className="text-sm font-medium">{user?.name}</p>
                                    <p className="text-xs text-muted-foreground">{user?.email}</p>
                                </DropdownMenuLabel>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem onSelect={() => router.post('/logout')}>
                                    <LogOut className="size-4" />
                                    Sign out
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                </header>
                <main className="mx-auto w-full max-w-7xl flex-1 space-y-6 p-4 md:p-8">{children}</main>
            </div>
            <Toaster richColors position="bottom-right" />
        </div>
    );
}

export function AppLayout({ children }: { children: ReactNode }) {
    return (
        <ThemeProvider>
            <TooltipProvider>
                <Shell>{children}</Shell>
            </TooltipProvider>
        </ThemeProvider>
    );
}

export const withAppLayout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
