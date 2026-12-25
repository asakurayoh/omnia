import { usePage } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useId, useState } from 'react';

import { ImageField } from '@/components/image-field';
import { SaveButton } from '@/components/save-button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { type AvatarPicture, UserAvatar } from '@/components/user-avatar';
import { useForm } from '@/hooks/use-form';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { centeredArea } from '@/lib/image-area';
import { savedImage, type ShownImage } from '@/lib/images';
import type { ImageArea, Picture, SharedProps, User } from '@/types';

/** The picture of the signed-in user. */
export function PictureCard() {
    const { user } = usePage<SharedProps>().props.auth;

    // Remounted once another picture is saved, so that it starts again from what is saved.
    return (
        user && (
            <PictureForm
                key={JSON.stringify([user.picture, user.image?.id, user.image_crop, user.email])}
                user={user}
            />
        )
    );
}

type FormData = {
    picture: Picture;
    /** The file that replaces the image, if any. */
    image: File | null;
    remove_image: boolean;
    image_crop: ImageArea | null;
};

function PictureForm({ user }: { user: User }) {
    const t = useTranslation();
    const titleId = useId();
    const { shake, ...shaking } = useShake();
    const [preview, setPreview] = useState<ShownImage | null>(null);
    const [isReading, setIsReading] = useState(false);
    const [hasNoGravatar, setHasNoGravatar] = useState(false);
    const form = useForm<FormData>({
        picture: user.picture,
        image: null,
        remove_image: false,
        image_crop: user.image_crop,
    });
    const { picture, image: file, remove_image: isRemoved, image_crop: area } = form.data;
    const saved = user.image && !isRemoved ? savedImage('/profile', user.image, '192px') : null;
    const image = file ? preview : saved;

    // Only what shows is saved: neither a file nor an area chosen before going back to another picture. A removal is,
    // since there is no image left to come back to.
    const showsImage = picture === 'image';
    const isMoved = showsImage && !!area && JSON.stringify(area) !== JSON.stringify(user.image_crop);
    const isChanged = picture !== user.picture || isRemoved || (showsImage && !!file) || isMoved;

    /** With neither a file nor `remove`, the saved image and its area are back. */
    const setImage = (chosen: { file: File; preview: ShownImage } | null, remove = false) => {
        setPreview(chosen?.preview ?? null);
        form.setData({
            picture: 'image',
            image: chosen?.file ?? null,
            remove_image: remove,
            image_crop: chosen ? centeredArea(chosen.preview) : remove ? null : user.image_crop,
        });
        form.clearErrors();
    };

    const submit = (event: FormEvent) => {
        event.preventDefault();
        if (!isChanged || isReading) return;

        form.transform(() => ({
            picture,
            ...(isRemoved && !file ? { remove_image: true } : {}),
            ...(showsImage && file ? { image: file } : {}),
            ...(showsImage && area ? { image_crop: area } : {}),
        }));
        form.put('/profile/picture', { preserveScroll: true, onError: shake, onStart: shaking.onAnimationEnd });
    };

    const shown: Record<Picture, AvatarPicture> = {
        icon: null,
        gravatar: { gravatar: user.gravatar },
        image: image && area && { image, area },
    };
    const email = <strong className="text-foreground font-medium wrap-anywhere">{user.email}</strong>;
    const isMissing = picture === 'gravatar' && hasNoGravatar;

    return (
        <Card data-image-drop>
            <CardHeader>
                <CardTitle id={titleId}>{t('profile.picture')}</CardTitle>
            </CardHeader>
            <CardContent>
                <form onSubmit={submit} className="flex flex-col gap-6">
                    <div className="grid gap-6 md:grid-cols-2">
                        <div
                            role="img"
                            aria-label={t('profile.picture_preview')}
                            className="justify-self-center md:order-last md:justify-self-start"
                        >
                            <UserAvatar
                                picture={shown[picture]}
                                size={112}
                                onLoadingStatusChange={(status) => {
                                    if (picture === 'gravatar' && status !== 'idle')
                                        setHasNoGravatar(status === 'error');
                                }}
                            />
                        </div>
                        <RadioGroup<Picture>
                            value={picture}
                            onValueChange={(value) => {
                                if (value) form.setData('picture', value);
                                form.clearErrors();
                            }}
                            aria-labelledby={titleId}
                            className="content-start gap-6"
                        >
                            <Choice value="icon" name={t('profile.icon')} description={t('profile.icon_description')} />
                            <Choice
                                value="gravatar"
                                name={t('profile.gravatar')}
                                description={t.rich(
                                    isMissing ? 'profile.gravatar_missing' : 'profile.gravatar_description',
                                    { email },
                                )}
                            />
                            <Choice
                                value="image"
                                name={t('profile.image')}
                                description={t('profile.image_description')}
                            >
                                {/* Hidden rather than gone: it takes an image dropped on the card at any time. */}
                                <div className={showsImage ? (image ? 'mt-3' : 'mt-3 sm:w-32') : 'hidden'}>
                                    <ImageField
                                        file={file}
                                        saved={saved}
                                        onChange={(chosen, read) => setImage({ file: chosen, preview: read })}
                                        onRemove={() => setImage(null, !!user.image)}
                                        onRestore={user.image && (file || isRemoved) ? () => setImage(null) : undefined}
                                        onRefuse={(error) => {
                                            form.setData('picture', 'image');
                                            form.setError('image', error);
                                        }}
                                        onReading={setIsReading}
                                        area={area}
                                        onAreaChange={(moved) => form.setData('image_crop', moved)}
                                        error={t.message(form.errors.image ?? form.errors.image_crop)}
                                    />
                                </div>
                            </Choice>
                        </RadioGroup>
                    </div>
                    <div>
                        <SaveButton processing={form.processing} changed={isChanged && !isReading} shaking={shaking} />
                    </div>
                </form>
            </CardContent>
        </Card>
    );
}

/** A radio button with its name and its description, which choose it too, and what the choice needs under them. */
function Choice({
    value,
    name,
    description,
    children,
}: {
    value: Picture;
    name: string;
    description: ReactNode;
    children?: ReactNode;
}) {
    const id = useId();

    return (
        <div>
            <label className="flex cursor-pointer items-start gap-3 text-sm">
                <RadioGroupItem
                    value={value}
                    aria-labelledby={`${id}-name`}
                    aria-describedby={`${id}-description`}
                    className="mt-0.5"
                />
                <span className="flex min-w-0 flex-col gap-0.5">
                    <span id={`${id}-name`} className="font-medium">
                        {name}
                    </span>
                    <span id={`${id}-description`} className="text-muted-foreground">
                        {description}
                    </span>
                </span>
            </label>
            {children && <div className="pl-7">{children}</div>}
        </div>
    );
}
