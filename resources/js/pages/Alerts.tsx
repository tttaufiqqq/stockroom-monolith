import { Link, router, usePage } from '@inertiajs/react';

import { useState } from 'react';

import { Layout } from '../components/layout';
import { Button, Card, formatDate } from '../components/ui';
import type { AlertStatus, ReorderAlert, Shared } from '../types';

const tabs: AlertStatus[] = ['open', 'acknowledged', 'resolved'];

export default function Alerts({ alerts, status }: { alerts: ReorderAlert[]; status: AlertStatus }) {
    const { can } = usePage<Shared>().props.auth;
    const [pending, setPending] = useState<string | null>(null);

    function act(alert: ReorderAlert, action: 'acknowledgement' | 'resolution') {
        const url = `/alerts/${alert.id}/${action}`;

        router.post(
            url,
            {},
            { preserveScroll: true, onStart: () => setPending(url), onFinish: () => setPending(null) },
        );
    }

    const state = (alert: ReorderAlert, action: 'acknowledgement' | 'resolution') => ({
        loading: pending === `/alerts/${alert.id}/${action}`,
        disabled: pending !== null,
        onClick: () => act(alert, action),
    });

    return (
        <Layout title="Reorder alerts">
            <div className="mb-4 flex gap-1">
                {tabs.map((tab) => (
                    <Link
                        key={tab}
                        href={`/alerts?status=${tab}`}
                        className={`rounded-md px-3 py-1.5 text-sm capitalize ${status === tab ? 'bg-zinc-900 text-white' : 'text-zinc-600 hover:bg-zinc-100'}`}
                    >
                        {tab}
                    </Link>
                ))}
            </div>

            <Card>
                <ul className="divide-y divide-zinc-100 text-sm">
                    {alerts.map((alert) => (
                        <li key={alert.id} className="flex flex-wrap items-center gap-3 px-4 py-3">
                            <div>
                                <Link href={`/products/${alert.product_id}`} className="font-medium hover:underline">
                                    {alert.product.name}
                                </Link>
                                <span className="block text-xs text-zinc-500">
                                    Order {alert.suggested_quantity} · raised {formatDate(alert.triggered_at)}
                                    {alert.resolved_at &&
                                        ` · resolved by ${alert.resolver?.name} ${formatDate(alert.resolved_at)}`}
                                </span>
                            </div>
                            <div className="ml-auto flex gap-2">
                                {alert.status === 'open' && (
                                    <Button variant="secondary" icon="eye" {...state(alert, 'acknowledgement')}>
                                        Acknowledge
                                    </Button>
                                )}
                                {alert.status !== 'resolved' && can.resolveAlerts && (
                                    <Button icon="check-circle" {...state(alert, 'resolution')}>
                                        Resolve
                                    </Button>
                                )}
                            </div>
                        </li>
                    ))}
                    {alerts.length === 0 && (
                        <li className="px-4 py-8 text-center text-zinc-500">No {status} alerts.</li>
                    )}
                </ul>
            </Card>
        </Layout>
    );
}
