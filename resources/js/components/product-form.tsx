import { useForm } from '@inertiajs/react';
import type { SubmitEvent } from 'react';

import type { Category, Product, Supplier } from '../types';
import { Button, Field, Modal, input } from './ui';

interface Props {
    product: Product | null;
    categories: Category[];
    suppliers: Supplier[];
    onClose: () => void;
}

/** Add (product = null) or edit a product in a modal. */
export function ProductFormModal({ product, categories, suppliers, onClose }: Props) {
    const { data, setData, post, put, processing, errors } = useForm({
        sku: product?.sku ?? '',
        name: product?.name ?? '',
        category_id: String(product?.category_id ?? ''),
        supplier_id: String(product?.supplier_id ?? ''),
        unit_cost: product?.unit_cost ?? '',
        unit_price: product?.unit_price ?? '',
        reorder_point_override: String(product?.reorder_point_override ?? ''),
        reorder_quantity: String(product?.reorder_quantity ?? ''),
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();

        if (product) {
            put(`/products/${product.id}`, { preserveScroll: true, onSuccess: onClose });
        } else {
            post('/products');
        }
    }

    const field = (name: keyof typeof data, label: string, props: object = {}) => (
        <Field label={label} error={errors[name]}>
            <input
                value={data[name]}
                onChange={(event) => setData(name, event.target.value)}
                className={input}
                required
                {...props}
            />
        </Field>
    );

    const select = (name: 'category_id' | 'supplier_id', label: string, options: { id: number; name: string }[]) => (
        <Field label={label} error={errors[name]}>
            <select
                value={data[name]}
                onChange={(event) => setData(name, event.target.value)}
                className={input}
                required
            >
                <option value="">Choose…</option>
                {options.map((option) => (
                    <option key={option.id} value={option.id}>
                        {option.name}
                    </option>
                ))}
            </select>
        </Field>
    );

    return (
        <Modal title={product ? `Edit ${product.name}` : 'Add product'} onClose={onClose} wide>
            <form onSubmit={submit} className="grid gap-3 sm:grid-cols-2">
                {field('name', 'Name')}
                {field('sku', 'SKU')}
                {select('category_id', 'Category', categories)}
                {select('supplier_id', 'Supplier', suppliers)}
                {field('unit_cost', 'Unit cost', { type: 'number', step: '0.01', min: 0 })}
                {field('unit_price', 'Unit price', { type: 'number', step: '0.01', min: 0 })}
                {field('reorder_quantity', 'Reorder quantity', { type: 'number', min: 1 })}
                {field('reorder_point_override', 'Reorder point (blank = suggested)', {
                    type: 'number',
                    min: 0,
                    required: false,
                })}

                <div className="flex justify-end gap-2 sm:col-span-2">
                    <Button variant="secondary" icon="x" onClick={onClose}>
                        Cancel
                    </Button>
                    <Button type="submit" icon="save" loading={processing}>
                        Save
                    </Button>
                </div>
            </form>
        </Modal>
    );
}
