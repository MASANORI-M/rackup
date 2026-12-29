import { Form, Head, Link } from '@inertiajs/react';

import { Field, SubmitButton, TextInput } from '../../components/field';
import AppLayout from '../../layouts/app-layout';

/** サーバーの `Me/Edit` が渡す props（キーは Rust 側の `props!` と同じ）。 */
interface Props {
    name: string;
    displayName: string | null;
    note: string | null;
}

/** マイページ（`GET /me`）。名前、表示名、メモを `PATCH /me` で更新する。 */
export default function Edit({ name, displayName, note }: Props) {
    return (
        <AppLayout>
            <Head title="マイページ" />
            <div className="mx-auto max-w-lg">
                <h1 className="mb-4 text-xl font-semibold">マイページ</h1>
                <Form
                    action="/me"
                    method="patch"
                    className="flex flex-col gap-4 rounded-xl border border-zinc-200 bg-white p-6 shadow-sm"
                >
                    {({ errors, processing, wasSuccessful }) => (
                        <>
                            <Field label="名前" name="name" error={errors.name}>
                                <TextInput id="name" name="name" defaultValue={name} maxLength={255} required />
                            </Field>
                            <Field
                                label="表示名"
                                name="display_name"
                                error={errors.display_name}
                                hint="チームのチャットなどで名前の代わりに表示します。"
                            >
                                <TextInput
                                    id="display_name"
                                    name="display_name"
                                    defaultValue={displayName ?? ''}
                                    maxLength={255}
                                />
                            </Field>
                            <Field label="メモ" name="note" error={errors.note}>
                                <textarea
                                    id="note"
                                    name="note"
                                    defaultValue={note ?? ''}
                                    maxLength={1000}
                                    rows={4}
                                    className="w-full rounded-md border border-zinc-300 bg-white px-3 py-2 text-base shadow-sm focus:border-zinc-900 focus:ring-2 focus:ring-zinc-900/10 focus:outline-none"
                                />
                            </Field>
                            {wasSuccessful && <p className="text-sm text-emerald-700">保存しました。</p>}
                            <SubmitButton processing={processing}>保存する</SubmitButton>
                        </>
                    )}
                </Form>
                <p className="mt-4 text-sm">
                    <Link href="/password/change" className="text-zinc-600 underline">
                        パスワードを変更する
                    </Link>
                </p>
            </div>
        </AppLayout>
    );
}
