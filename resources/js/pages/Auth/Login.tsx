import { Form, Head, usePage } from '@inertiajs/react';

import { Field, SubmitButton, TextInput } from '../../components/field';

/**
 * ログイン画面（`GET /login`、サーバーの `Auth/Login`）。
 * 6 桁のログインIDとパスワードを `POST /login` に送る。エラー（間違い、ロック中）は `login_id` の下に出る。
 */
export default function Login() {
    const { name } = usePage<{ name: string }>().props;

    return (
        <>
            <Head title="ログイン" />
            <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-4">
                <div className="w-full max-w-sm rounded-xl border border-zinc-200 bg-white p-6 shadow-sm sm:p-8">
                    <h1 className="mb-6 text-center text-xl font-semibold text-zinc-900">{name}</h1>
                    <Form action="/login" method="post" resetOnSuccess={['password']} className="flex flex-col gap-4">
                        {({ errors, processing }) => (
                            <>
                                <Field label="ログインID（6桁）" name="login_id" error={errors.login_id}>
                                    <TextInput
                                        id="login_id"
                                        name="login_id"
                                        inputMode="numeric"
                                        pattern="[0-9]{6}"
                                        maxLength={6}
                                        autoComplete="username"
                                        autoFocus
                                        required
                                    />
                                </Field>
                                <Field label="パスワード" name="password" error={errors.password}>
                                    <TextInput
                                        id="password"
                                        name="password"
                                        type="password"
                                        autoComplete="current-password"
                                        required
                                    />
                                </Field>
                                <SubmitButton processing={processing}>ログイン</SubmitButton>
                            </>
                        )}
                    </Form>
                </div>
            </div>
        </>
    );
}
