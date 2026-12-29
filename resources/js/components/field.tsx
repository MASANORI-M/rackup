import type { ReactNode } from 'react';

/** `Field` が受け取る props。 */
interface FieldProps {
    label: string;
    name: string;
    error?: string;
    hint?: string;
    children?: ReactNode;
}

/** 入力欄に共通の Tailwind のクラス。 */
const inputClass =
    'w-full rounded-md border border-zinc-300 bg-white px-3 py-2 text-base text-zinc-900 shadow-sm focus:border-zinc-900 focus:ring-2 focus:ring-zinc-900/10 focus:outline-none';

/**
 * ラベル、入力欄（children）、ヒント、エラーをまとめた1項目。
 * `name` は入力欄の `id` と同じにする（ラベルと結びつけるため）。エラーがあるときは、ヒントの代わりにエラーを出す。
 */
export function Field({ label, name, error, hint, children }: FieldProps) {
    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={name} className="text-sm font-medium text-zinc-800">
                {label}
            </label>
            {children}
            {hint && !error && <p className="text-xs text-zinc-500">{hint}</p>}
            {error && (
                <p role="alert" className="text-sm text-red-600">
                    {error}
                </p>
            )}
        </div>
    );
}

/** 共通の見た目を付けた、1行の入力欄。`input` の props をそのまま渡せる。 */
export function TextInput(props: React.InputHTMLAttributes<HTMLInputElement>) {
    return <input {...props} className={inputClass} />;
}

/** フォームの送信ボタン。`processing`（送信中）の間は押せない。 */
export function SubmitButton({ processing, children }: { processing: boolean; children: ReactNode }) {
    return (
        <button
            type="submit"
            disabled={processing}
            className="w-full rounded-md bg-zinc-900 px-4 py-2.5 text-base font-medium text-white transition hover:bg-zinc-700 disabled:opacity-60"
        >
            {children}
        </button>
    );
}
