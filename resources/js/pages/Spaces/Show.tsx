import { Head } from '@inertiajs/react';

interface Props {
    space: {
        name: string;
    };
}

export default function Show({ space }: Props) {
    return (
        <>
            <Head title={space.name} />

            <main className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
                <h1 className="text-lg font-medium">{space.name}</h1>
            </main>
        </>
    );
}
