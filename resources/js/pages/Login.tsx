import { Head, useForm } from '@inertiajs/react';
import type { SubmitEvent } from 'react';

import { Button, Card, Field, input } from '../components/ui';

export default function Login() {
    const { data, setData, post, processing, errors } = useForm({ email: '', password: '' });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        post('/login');
    }

    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-4 text-zinc-900">
            <Head title="Log in" />

            <Card className="w-full max-w-sm p-6">
                <h1 className="mb-4 text-lg font-semibold">Log in to Stockroom</h1>

                <form onSubmit={submit} className="space-y-3">
                    <Field label="Email" error={errors.email}>
                        <input
                            type="email"
                            required
                            autoFocus
                            value={data.email}
                            onChange={(event) => setData('email', event.target.value)}
                            className={input}
                        />
                    </Field>
                    <Field label="Password" error={errors.password}>
                        <input
                            type="password"
                            required
                            value={data.password}
                            onChange={(event) => setData('password', event.target.value)}
                            className={input}
                        />
                    </Field>
                    <Button type="submit" icon="login" loading={processing} className="w-full">
                        Log in
                    </Button>
                </form>
            </Card>
        </div>
    );
}
