import { Head } from '@inertiajs/react';

import AppLayout from '../layouts/app-layout';

/** サーバーの `Home` が渡す props。 */
interface Props {
    name: string;
}

/** ホーム画面（`GET /`）。仮の画面で、ログイン中のユーザーの名前を出すだけ。 */
export default function Home({ name }: Props) {
    return (
        <AppLayout>
            <Head title="ホーム" />
            <h1 className="text-xl font-semibold">{name} さん、こんにちは</h1>
        </AppLayout>
    );
}
