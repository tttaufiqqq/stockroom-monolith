import { Link, usePage, usePoll } from '@inertiajs/react';
import { useState } from 'react';

import { Layout } from '../components/layout';
import { MovementForm } from '../components/movement-form';
import { ProductFormModal } from '../components/product-form';
import { Button, Card, input, Modal, StockBadge } from '../components/ui';
import type { Category, ProductStock, Shared, Supplier } from '../types';

type Filter = 'all' | 'low' | 'out';

const matches: Record<Filter, (product: ProductStock) => boolean> = {
    all: () => true,
    low: (product) => product.is_low,
    out: (product) => product.current_quantity === 0,
};

interface Props {
    products: ProductStock[];
    categories: Category[];
    suppliers: Supplier[];
}

export default function Dashboard({ products, categories, suppliers }: Props) {
    const { can } = usePage<Shared>().props.auth;
    const [search, setSearch] = useState('');
    const [filter, setFilter] = useState<Filter>('all');
    const [selected, setSelected] = useState<number | null>(null);
    const [adding, setAdding] = useState(false);

    usePoll(30_000);

    const term = search.trim().toLowerCase();
    const visible = products.filter(
        (product) =>
            matches[filter](product) &&
            [product.name, product.sku, product.category_name, product.supplier_name].some((text) =>
                text.toLowerCase().includes(term),
            ),
    );
    const active = products.find((product) => product.product_id === selected);

    const stats: { filter: Filter; label: string }[] = [
        { filter: 'all', label: 'Products' },
        { filter: 'low', label: 'At reorder point' },
        { filter: 'out', label: 'Out of stock' },
    ];

    return (
        <Layout
            title="Stock"
            actions={
                can.manageCatalog && (
                    <Button icon="plus" onClick={() => setAdding(true)}>
                        Add product
                    </Button>
                )
            }
        >
            <div className="mb-4 grid grid-cols-3 gap-3">
                {stats.map((stat) => (
                    <button
                        key={stat.filter}
                        type="button"
                        aria-pressed={filter === stat.filter}
                        onClick={() => setFilter(stat.filter)}
                        className={`cursor-pointer rounded-lg border bg-white p-4 text-left ${filter === stat.filter ? 'border-zinc-900' : 'border-zinc-200 hover:border-zinc-400'}`}
                    >
                        <span className="block text-2xl font-semibold">
                            {products.filter(matches[stat.filter]).length}
                        </span>
                        <span className="text-sm text-zinc-600">{stat.label}</span>
                    </button>
                ))}
            </div>

            <input
                type="search"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                placeholder="Search name, SKU, category or supplier"
                aria-label="Search products"
                className={`${input} mb-4`}
            />

            <Card className="overflow-x-auto">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-zinc-200 text-zinc-500">
                        <tr>
                            <th className="px-4 py-2 font-medium">Product</th>
                            <th className="px-4 py-2 text-right font-medium">In stock</th>
                            <th className="px-4 py-2 text-right font-medium">Reorder at</th>
                            <th className="px-4 py-2 font-medium">Status</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {visible.map((product) => (
                            <tr key={product.product_id} className="hover:bg-zinc-50">
                                <td className="px-4 py-2">
                                    <Link
                                        href={`/products/${product.product_id}`}
                                        className="font-medium hover:underline"
                                    >
                                        {product.name}
                                    </Link>
                                    <span className="block text-xs text-zinc-500">
                                        {product.sku} · {product.category_name}
                                    </span>
                                </td>
                                <td className="px-4 py-2 text-right tabular-nums">{product.current_quantity}</td>
                                <td className="px-4 py-2 text-right tabular-nums">{product.reorder_point}</td>
                                <td className="px-4 py-2">
                                    <StockBadge low={product.is_low} quantity={product.current_quantity} />
                                </td>
                                <td className="px-4 py-2 text-right">
                                    <Button
                                        variant="secondary"
                                        icon="clipboard"
                                        onClick={() => setSelected(product.product_id)}
                                    >
                                        Record
                                    </Button>
                                </td>
                            </tr>
                        ))}
                        {visible.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-4 py-8 text-center text-zinc-500">
                                    No products match.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </Card>

            {adding && (
                <ProductFormModal
                    product={null}
                    categories={categories}
                    suppliers={suppliers}
                    onClose={() => setAdding(false)}
                />
            )}

            {active && (
                <Modal title={active.name} onClose={() => setSelected(null)}>
                    <MovementForm key={active.product_id} product={active} onDone={() => setSelected(null)} />
                    <Button variant="secondary" icon="x" onClick={() => setSelected(null)} className="mt-3 w-full">
                        Close
                    </Button>
                </Modal>
            )}
        </Layout>
    );
}
