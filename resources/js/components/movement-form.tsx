import { useForm, usePage } from '@inertiajs/react';
import type { SubmitEvent } from 'react';

import type { ProductStock, Shared, TransactionType } from '../types';
import { Button, Field, input } from './ui';

const types: { value: TransactionType; label: string }[] = [
    { value: 'sale', label: 'Sale' },
    { value: 'restock', label: 'Restock' },
    { value: 'return', label: 'Return' },
    { value: 'adjustment', label: 'Adjust' },
];

export function MovementForm({ product, onDone }: { product: ProductStock; onDone?: () => void }) {
    const { can } = usePage<Shared>().props.auth;
    const { data, setData, post, processing, errors, reset } = useForm({
        kind: 'sale' as TransactionType,
        quantity: '',
        reference_note: '',
    });

    const quantity = Number(data.quantity) || 0;
    const after = product.current_quantity + (data.kind === 'sale' ? -quantity : quantity);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        post(`/products/${product.product_id}/transactions`, {
            preserveScroll: true,
            onSuccess: () => {
                reset('quantity', 'reference_note');
                onDone?.();
            },
        });
    }

    return (
        <form onSubmit={submit} className="space-y-3">
            <div className="flex rounded-md border border-zinc-300 p-0.5">
                {types
                    .filter((type) => type.value !== 'adjustment' || can.adjustStock)
                    .map((type) => (
                        <button
                            key={type.value}
                            type="button"
                            aria-pressed={data.kind === type.value}
                            onClick={() => setData('kind', type.value)}
                            className={`flex-1 cursor-pointer rounded px-2 py-1.5 text-sm ${data.kind === type.value ? 'bg-zinc-900 text-white' : 'text-zinc-600 hover:bg-zinc-100'}`}
                        >
                            {type.label}
                        </button>
                    ))}
            </div>

            <Field
                label={data.kind === 'adjustment' ? 'Quantity (use - to remove)' : 'Quantity'}
                error={errors.quantity}
            >
                <input
                    type="number"
                    step="1"
                    required
                    autoFocus
                    min={data.kind === 'adjustment' ? undefined : 1}
                    value={data.quantity}
                    onChange={(event) => setData('quantity', event.target.value)}
                    className={input}
                />
            </Field>

            <Field label="Note (optional)" error={errors.reference_note}>
                <input
                    value={data.reference_note}
                    onChange={(event) => setData('reference_note', event.target.value)}
                    placeholder="PO number, receipt…"
                    className={input}
                />
            </Field>

            <div className="flex items-center justify-between gap-3 text-sm">
                <span className={after < 0 ? 'text-red-700' : 'text-zinc-600'}>
                    Stock: {product.current_quantity} → <strong>{after}</strong>
                </span>
                <Button type="submit" icon="clipboard" loading={processing} disabled={quantity === 0 || after < 0}>
                    Record
                </Button>
            </div>
        </form>
    );
}
