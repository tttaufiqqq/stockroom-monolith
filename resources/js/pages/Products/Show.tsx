import { Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Icon } from '../../components/icons';
import { Layout } from '../../components/layout';
import { MovementForm } from '../../components/movement-form';
import { ProductFormModal } from '../../components/product-form';
import { Button, Card, formatDate, money, StockBadge } from '../../components/ui';
import type { Category, Product, ProductStock, Shared, StockTransaction, Supplier } from '../../types';

interface Props {
    product: Product;
    stock: ProductStock;
    transactions: { data: StockTransaction[]; prev_page_url: string | null; next_page_url: string | null };
    velocity: { id: number; period_end: string; avg_daily_sales: string }[];
    categories: Category[];
    suppliers: Supplier[];
}

export default function Show({ product, stock, transactions, velocity, categories, suppliers }: Props) {
    const { can } = usePage<Shared>().props.auth;
    const [editing, setEditing] = useState(false);

    const facts = [
        ['Reorder point', `${stock.reorder_point}${product.reorder_point_override === null ? '' : ' (manual)'}`],
        ['Suggested point', stock.suggested_reorder_point],
        ['Reorder quantity', stock.reorder_quantity],
        ['Avg. daily sales', stock.avg_daily_sales],
        ['Supplier', `${stock.supplier_name} · ${stock.lead_time_days} days`],
        ['Cost / price', `${money(product.unit_cost)} / ${money(product.unit_price)}`],
    ];

    return (
        <Layout
            title={product.name}
            actions={
                can.manageCatalog && (
                    <Button variant="secondary" icon="pencil" onClick={() => setEditing(true)}>
                        Edit
                    </Button>
                )
            }
        >
            {editing && (
                <ProductFormModal
                    product={product}
                    categories={categories}
                    suppliers={suppliers}
                    onClose={() => setEditing(false)}
                />
            )}

            <div className="grid gap-4 md:grid-cols-[1fr_320px]">
                <div className="space-y-4">
                    <Card className="p-4">
                        <div className="mb-3 flex items-center gap-3">
                            <span className="text-3xl font-semibold tabular-nums">{stock.current_quantity}</span>
                            <span className="text-sm text-zinc-600">in stock · {product.sku}</span>
                            <StockBadge low={stock.is_low} quantity={stock.current_quantity} />
                        </div>
                        <dl className="grid grid-cols-2 gap-3 text-sm sm:grid-cols-3">
                            {facts.map(([label, value]) => (
                                <div key={label}>
                                    <dt className="text-zinc-500">{label}</dt>
                                    <dd className="font-medium">{value}</dd>
                                </div>
                            ))}
                        </dl>
                    </Card>

                    <Card>
                        <h2 className="border-b border-zinc-200 px-4 py-3 font-semibold">History</h2>
                        <ul className="divide-y divide-zinc-100 text-sm">
                            {transactions.data.map((transaction) => (
                                <li key={transaction.id} className="flex items-center gap-3 px-4 py-2">
                                    <span
                                        className={`w-14 text-right font-medium tabular-nums ${transaction.quantity < 0 ? 'text-red-700' : 'text-emerald-700'}`}
                                    >
                                        {transaction.quantity > 0 ? '+' : ''}
                                        {transaction.quantity}
                                    </span>
                                    <span className="capitalize">{transaction.kind}</span>
                                    <span className="truncate text-zinc-500">{transaction.reference_note}</span>
                                    <span className="ml-auto text-right text-xs text-zinc-500">
                                        {transaction.author.name}
                                        <br />
                                        {formatDate(transaction.created_at)}
                                    </span>
                                </li>
                            ))}
                            {transactions.data.length === 0 && (
                                <li className="px-4 py-6 text-center text-zinc-500">No movements yet.</li>
                            )}
                        </ul>
                        <div className="flex justify-between border-t border-zinc-200 px-4 py-2 text-sm">
                            {transactions.prev_page_url ? (
                                <Link
                                    href={transactions.prev_page_url}
                                    preserveScroll
                                    className="inline-flex items-center gap-1 hover:underline"
                                >
                                    <Icon name="arrow-left" />
                                    Newer
                                </Link>
                            ) : (
                                <span />
                            )}
                            {transactions.next_page_url && (
                                <Link
                                    href={transactions.next_page_url}
                                    preserveScroll
                                    className="inline-flex items-center gap-1 hover:underline"
                                >
                                    Older
                                    <Icon name="arrow-right" />
                                </Link>
                            )}
                        </div>
                    </Card>
                </div>

                <div className="space-y-4">
                    <Card className="p-4">
                        <h2 className="mb-3 font-semibold">Record movement</h2>
                        <MovementForm product={stock} />
                    </Card>

                    {velocity.length > 0 && (
                        <Card className="p-4 text-sm">
                            <h2 className="mb-2 font-semibold">Sales velocity</h2>
                            <ul className="space-y-1">
                                {velocity.map((period) => (
                                    <li key={period.id} className="flex justify-between">
                                        <span className="text-zinc-500">30 days to {period.period_end}</span>
                                        <span className="tabular-nums">{period.avg_daily_sales}/day</span>
                                    </li>
                                ))}
                            </ul>
                        </Card>
                    )}
                </div>
            </div>
        </Layout>
    );
}
