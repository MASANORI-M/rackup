import { Form, Head } from '@inertiajs/react';

import { Field, SubmitButton, TextInput } from '../../components/field';
import AppLayout from '../../layouts/app-layout';

/** サーバーの `Auth/ChangePassword` が渡す props。 */
interface Props {
    /** 初回ログインなどで、変更が必須かどうか（真なら案内を出し、ナビを隠す）。 */
    required: boolean;
}

/** パスワード変更の画面（`GET /password/change`）。`PUT /password` に3つの入力を送る。 */
export default function ChangePassword({ required }: Props) {
    return (
        <AppLayout nav={!required}>
            <Head title="パスワードの変更" />
            <div className="mx-auto max-w-sm">
                <h1 className="mb-2 text-xl font-semibold">パスワードの変更</h1>
                {required && (
                    <p className="mb-4 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900">
                        初回ログインです。続けるには、新しいパスワードに変更してください。
                    </p>
                )}
                <Form
                    action="/password"
                    method="put"
                    resetOnSuccess
                    className="flex flex-col gap-4 rounded-xl border border-zinc-200 bg-white p-6 shadow-sm"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="現在のパスワード" name="current_password" error={errors.current_password}>
                                <TextInput
                                    id="current_password"
                                    name="current_password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <Field
                                label="新しいパスワード"
                                name="password"
                                error={errors.password}
                                hint="8文字以上。現在のものとは別の値にしてください。"
                            >
                                <TextInput
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
                                    minLength={8}
                                    required
                                />
                            </Field>
                            <Field
                                label="新しいパスワード（確認）"
                                name="password_confirmation"
                                error={errors.password_confirmation}
                            >
                                <TextInput
                                    id="password_confirmation"
                                    name="password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                />
                            </Field>
                            <SubmitButton processing={processing}>変更する</SubmitButton>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
