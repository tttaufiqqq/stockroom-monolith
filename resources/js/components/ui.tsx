import { router } from '@inertiajs/react';
import { useEffect, useRef, useState, type ComponentProps, type ReactNode } from 'react';

import { Icon, type IconName } from './icons';

export const input =
    'w-full rounded-md border border-zinc-300 bg-white px-3 py-2 text-sm outline-none focus:border-zinc-900 focus:ring-1 focus:ring-zinc-900';

const variants = {
    primary: 'bg-zinc-900 text-white hover:bg-zinc-700',
    secondary: 'border border-zinc-300 bg-white text-zinc-800 hover:bg-zinc-100',
    danger: 'text-red-700 hover:bg-red-50',
    destructive: 'bg-red-700 text-white hover:bg-red-800',
};

export const button = (variant: keyof typeof variants = 'primary') =>
    `inline-flex cursor-pointer items-center justify-center gap-2 rounded-md px-3 py-2 text-sm font-medium transition-colors disabled:cursor-default disabled:opacity-50 ${variants[variant]}`;

export function Spinner() {
    return (
        <span
            aria-hidden="true"
            className="size-4 animate-spin rounded-full border-2 border-current border-r-transparent"
        />
    );
}

export function Button({
    variant,
    loading = false,
    icon,
    disabled,
    className = '',
    children,
    ...props
}: ComponentProps<'button'> & { variant?: keyof typeof variants; loading?: boolean; icon?: IconName }) {
    return (
        <button
            type="button"
            {...props}
            disabled={disabled || loading}
            aria-busy={loading}
            className={`${button(variant)} ${className}`}
        >
            {loading ? <Spinner /> : icon && <Icon name={icon} />}
            {children}
        </button>
    );
}

/** A native modal dialog: it traps focus, closes on Escape, and blurs the page behind it. */
export function Modal({
    title,
    onClose,
    wide = false,
    children,
}: {
    title: string;
    onClose: () => void;
    wide?: boolean;
    children: ReactNode;
}) {
    const dialog = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        const element = dialog.current;
        element?.showModal();
        element?.querySelector('input')?.focus();

        return () => element?.close();
    }, []);

    return (
        <dialog
            ref={dialog}
            aria-label={title}
            onCancel={(event) => {
                event.preventDefault();
                onClose();
            }}
            onClick={(event) => event.target === event.currentTarget && onClose()}
            className={`m-auto w-full ${wide ? 'max-w-2xl' : 'max-w-sm'} rounded-lg text-zinc-900 shadow-xl backdrop:bg-black/30 backdrop:backdrop-blur-sm`}
        >
            <div className="p-5">
                <h2 className="mb-3 font-semibold">{title}</h2>
                {children}
            </div>
        </dialog>
    );
}

export function ConfirmDelete({ name, url, onClose }: { name: string; url: string; onClose: () => void }) {
    const [deleting, setDeleting] = useState(false);

    function destroy() {
        router.delete(url, { preserveScroll: true, onStart: () => setDeleting(true), onFinish: onClose });
    }

    return (
        <Modal title={`Delete ${name}?`} onClose={onClose}>
            <p className="mb-4 text-sm text-zinc-600">This cannot be undone.</p>
            <div className="flex justify-end gap-2">
                <Button variant="secondary" icon="x" onClick={onClose}>
                    Cancel
                </Button>
                <Button loading={deleting} icon="trash" onClick={destroy} variant="destructive">
                    Delete
                </Button>
            </div>
        </Modal>
    );
}

export function Card({ children, className = '' }: { children: ReactNode; className?: string }) {
    return <section className={`rounded-lg border border-zinc-200 bg-white ${className}`}>{children}</section>;
}

export function Field({ label, error, children }: { label: string; error?: string; children: ReactNode }) {
    return (
        <label className="block text-sm">
            <span className="mb-1 block font-medium text-zinc-700">{label}</span>
            {children}
            {error && <span className="mt-1 block text-red-700">{error}</span>}
        </label>
    );
}

export function StockBadge({ low, quantity }: { low: boolean; quantity: number }) {
    const [style, label] =
        quantity === 0
            ? ['bg-red-100 text-red-800', 'Out of stock']
            : low
              ? ['bg-amber-100 text-amber-800', 'Low']
              : ['bg-emerald-100 text-emerald-800', 'OK'];

    return <span className={`rounded-full px-2 py-0.5 text-xs font-medium whitespace-nowrap ${style}`}>{label}</span>;
}

export const formatDate = (value: string) =>
    new Date(value).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });

export const money = (value: string | number) => Number(value).toFixed(2);
