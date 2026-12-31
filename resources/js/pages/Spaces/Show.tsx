import { PlainLayout } from '@/layouts/plain-layout';

interface Props {
    space: {
        name: string;
    };
}

export default function Show({ space }: Props) {
    return (
        <PlainLayout>
            <h1 className="text-2xl font-semibold">{space.name}</h1>
        </PlainLayout>
    );
}
