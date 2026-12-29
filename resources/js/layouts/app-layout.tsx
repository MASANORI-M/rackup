import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

/** どの画面にも共有される props（サーバーの `HandleInertiaRequests` が渡す）。 */
interface SharedProps {
    name: string;
    status?: string | null;
    [key: string]: unknown;
}

/**
 * ログイン後の画面に共通の枠。ヘッダー（アプリ名、ホーム、マイページ、ログアウト）と、フラッシュメッセージを出す。
 * `nav` を偽にすると、ナビを隠す（パスワードの強制変更の画面で、ほかへ行けないようにするため）。
 */
export default function AppLayout({ children, nav = true }: { children: ReactNode; nav?: boolean }) {
    const { name, status } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900">
            <header className="border-b border-zinc-200 bg-white">
                <div className="mx-auto flex max-w-3xl items-center justify-between gap-4 px-4 py-3">
                    <span className="text-lg font-semibold">{name}</span>
                    {nav && (
                        <nav className="flex items-center gap-4 text-sm">
                            <Link href="/" className="hover:underline">
                                ホーム
                            </Link>
                            <Link href="/me" className="hover:underline">
                                マイページ
                            </Link>
                            <Link href="/logout" method="post" as="button" className="text-zinc-500 hover:underline">
                                ログアウト
                            </Link>
                        </nav>
                    )}
                </div>
            </header>
            <main className="mx-auto max-w-3xl px-4 py-8">
                {typeof status === 'string' && (
                    <p className="mb-4 rounded-md bg-emerald-50 px-3 py-2 text-sm text-emerald-800">{status}</p>
                )}
                {children}
            </main>
        </div>
    );
}
