import { useForm, usePage } from '@inertiajs/react';
import { useState, type SubmitEvent } from 'react';

import { Layout } from '../components/layout';
import { Button, Card, ConfirmDelete, Field, Modal, input } from '../components/ui';
import type { Shared, Supplier } from '../types';

export default function Suppliers({ suppliers }: { suppliers: Supplier[] }) {
    const { auth, errors } = usePage<Shared>().props;
    const [editing, setEditing] = useState<Supplier | 'new' | null>(null);
    const [doomed, setDoomed] = useState<Supplier | null>(null);

    return (
        <Layout
            title="Suppliers"
            actions={
                auth.can.manageCatalog && (
                    <Button icon="plus" onClick={() => setEditing('new')}>
                        Add supplier
                    </Button>
                )
            }
        >
            {errors.supplier && <p className="mb-3 text-sm text-red-700">{errors.supplier}</p>}

            {editing && (
                <SupplierForm
                    key={editing === 'new' ? 'new' : editing.id}
                    supplier={editing === 'new' ? null : editing}
                    onDone={() => setEditing(null)}
                />
            )}

            <Card>
                <ul className="divide-y divide-zinc-100 text-sm">
                    {suppliers.map((supplier) => (
                        <li key={supplier.id} className="flex flex-wrap items-center gap-3 px-4 py-3">
                            <div>
                                <span className="font-medium">{supplier.name}</span>
                                <span className="block text-xs text-zinc-500">
                                    {supplier.contact_email} · {supplier.contact_phone} · {supplier.lead_time_days} day
                                    lead time
                                </span>
                            </div>
                            {auth.can.manageCatalog && (
                                <div className="ml-auto flex gap-2">
                                    <Button variant="secondary" icon="pencil" onClick={() => setEditing(supplier)}>
                                        Edit
                                    </Button>
                                    <Button variant="danger" icon="trash" onClick={() => setDoomed(supplier)}>
                                        Delete
                                    </Button>
                                </div>
                            )}
                        </li>
                    ))}
                </ul>
            </Card>

            {doomed && (
                <ConfirmDelete name={doomed.name} url={`/suppliers/${doomed.id}`} onClose={() => setDoomed(null)} />
            )}
        </Layout>
    );
}

function SupplierForm({ supplier, onDone }: { supplier: Supplier | null; onDone: () => void }) {
    const { data, setData, post, put, processing, errors } = useForm({
        name: supplier?.name ?? '',
        contact_email: supplier?.contact_email ?? '',
        contact_phone: supplier?.contact_phone ?? '',
        lead_time_days: String(supplier?.lead_time_days ?? ''),
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        const options = { preserveScroll: true, onSuccess: onDone };

        if (supplier) {
            put(`/suppliers/${supplier.id}`, options);
        } else {
            post('/suppliers', options);
        }
    }

    const fields = [
        ['name', 'Name', 'text'],
        ['contact_email', 'Email', 'email'],
        ['contact_phone', 'Phone', 'tel'],
        ['lead_time_days', 'Lead time (days)', 'number'],
    ] as const;

    return (
        <Modal title={supplier ? `Edit ${supplier.name}` : 'Add supplier'} onClose={onDone}>
            <form onSubmit={submit} className="grid gap-3">
                {fields.map(([name, label, type]) => (
                    <Field key={name} label={label} error={errors[name]}>
                        <input
                            type={type}
                            required
                            value={data[name]}
                            onChange={(event) => setData(name, event.target.value)}
                            className={input}
                        />
                    </Field>
                ))}
                <div className="flex justify-end gap-2">
                    <Button variant="secondary" icon="x" onClick={onDone}>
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
