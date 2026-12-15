import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import type { Shared } from '../types';
import { Icon, type IconName } from './icons';
import { button } from './ui';

const links: { href: string; label: string; icon: IconName }[] = [
    { href: '/', label: 'Stock', icon: 'boxes' },
    { href: '/alerts', label: 'Alerts', icon: 'bell' },
    { href: '/suppliers', label: 'Suppliers', icon: 'truck' },
    { href: '/categories', label: 'Categories', icon: 'tag' },
];

export function Layout({ title, actions, children }: { title: string; actions?: ReactNode; children: ReactNode }) {
    const { url, props, flash } = usePage<Shared>();
    const path = url.split('?')[0];

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900">
            <Head title={title} />

            <header className="border-b border-zinc-200 bg-white">
                <div className="mx-auto flex max-w-5xl flex-wrap items-center gap-x-6 gap-y-2 px-4 py-3">
                    <span className="font-semibold">Stockroom</span>
                    <nav className="flex gap-1">
                        {links.map((link) => (
                            <Link
                                key={link.href}
                                href={link.href}
                                prefetch
                                className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm ${path === link.href ? 'bg-zinc-100 font-medium' : 'text-zinc-600 hover:text-zinc-900'}`}
                            >
                                <Icon name={link.icon} />
                                {link.label}
                                {link.href === '/alerts' && props.openAlerts > 0 && (
                                    <span className="ml-1.5 rounded-full bg-red-600 px-1.5 text-xs text-white">
                                        {props.openAlerts}
                                    </span>
                                )}
                            </Link>
                        ))}
                    </nav>
                    <div className="ml-auto flex items-center gap-3 text-sm text-zinc-600">
                        <span>
                            {props.auth.user?.name} · {props.auth.user?.role}
                        </span>
                        <Link href="/logout" method="post" as="button" className={button('secondary')}>
                            <Icon name="logout" />
                            Log out
                        </Link>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-5xl px-4 py-6">
                <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                    <h1 className="text-xl font-semibold">{title}</h1>
                    {actions}
                </div>
                {children}
            </main>

            <Toast message={flash.toast} />
        </div>
    );
}

function Toast({ message }: { message: unknown }) {
    const [visible, setVisible] = useState(true);

    useEffect(() => {
        setVisible(true);
        const timer = setTimeout(() => setVisible(false), 3000);

        return () => clearTimeout(timer);
    }, [message]);

    if (typeof message !== 'string' || !visible) {
        return null;
    }

    return (
        <div
            role="status"
            className="fixed right-4 bottom-4 rounded-md bg-zinc-900 px-4 py-2 text-sm text-white shadow-lg"
        >
            {message}
        </div>
    );
}
