import { useForm, usePage } from '@inertiajs/react';
import { useState, type SubmitEvent } from 'react';

import { Layout } from '../components/layout';
import { Button, Card, ConfirmDelete, Field, Modal, input } from '../components/ui';
import type { Category, Shared } from '../types';

export default function Categories({ categories }: { categories: Category[] }) {
    const { auth, errors } = usePage<Shared>().props;
    const [adding, setAdding] = useState(false);
    const [doomed, setDoomed] = useState<Category | null>(null);

    return (
        <Layout
            title="Categories"
            actions={
                auth.can.manageCatalog && (
                    <Button icon="plus" onClick={() => setAdding(true)}>
                        Add category
                    </Button>
                )
            }
        >
            {errors.category && <p className="mb-3 text-sm text-red-700">{errors.category}</p>}

            {adding && <CategoryForm onDone={() => setAdding(false)} />}

            <Card>
                <ul className="divide-y divide-zinc-100 text-sm">
                    {categories.map((category) => (
                        <li key={category.id} className="flex items-center justify-between px-4 py-3">
                            <span className="font-medium">{category.name}</span>
                            {auth.can.manageCatalog && (
                                <Button variant="danger" icon="trash" onClick={() => setDoomed(category)}>
                                    Delete
                                </Button>
                            )}
                        </li>
                    ))}
                </ul>
            </Card>

            {doomed && (
                <ConfirmDelete name={doomed.name} url={`/categories/${doomed.id}`} onClose={() => setDoomed(null)} />
            )}
        </Layout>
    );
}

function CategoryForm({ onDone }: { onDone: () => void }) {
    const { data, setData, post, processing, errors } = useForm({ name: '' });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        post('/categories', { preserveScroll: true, onSuccess: onDone });
    }

    return (
        <Modal title="Add category" onClose={onDone}>
            <form onSubmit={submit} className="grid gap-3">
                <Field label="Name" error={errors.name}>
                    <input
                        required
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        className={input}
                    />
                </Field>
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
