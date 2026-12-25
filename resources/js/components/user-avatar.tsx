import { UserIcon } from 'lucide-react';
import type { ComponentProps } from 'react';

import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { placeOf } from '@/lib/image-area';
import { savedImage, type ShownImage } from '@/lib/images';
import type { ImageArea, User } from '@/types';

/** What an avatar shows: the user icon with `null`, a Gravatar by its address, or the visible area of an image. */
export type AvatarPicture = { gravatar: string } | { image: ShownImage; area: ImageArea } | null;

/** The picture that the user saved. */
export function pictureOf({ picture, gravatar, image, image_crop: area }: User): AvatarPicture {
    if (picture === 'gravatar') return { gravatar };

    return picture === 'image' && image && area ? { image: savedImage('/profile', image), area } : null;
}

/**
 * A user's picture in a squircle of `size` pixels, from one edge to the other, border included, never stretched. The user
 * icon shows while it loads and when it can't be loaded.
 */
export function UserAvatar({
    picture,
    size,
    onLoadingStatusChange,
}: {
    picture: AvatarPicture;
    size: number;
    onLoadingStatusChange?: ComponentProps<typeof Avatar>['onLoadingStatusChange'];
}) {
    const src = picture && ('gravatar' in picture ? picture.gravatar : picture.image.src);

    return (
        // Another picture starts over, with the icon until it loads.
        <Avatar key={src} style={{ width: size, height: size }} onLoadingStatusChange={onLoadingStatusChange}>
            {picture && 'gravatar' in picture && (
                <AvatarImage src={picture.gravatar} alt="" draggable={false} className="object-cover" />
            )}
            {picture && 'image' in picture && (
                <AvatarImage
                    src={picture.image.src}
                    srcSet={picture.image.srcSet}
                    // The whole image is wider than the frame, which only shows its visible area.
                    sizes={picture.image.srcSet && `${Math.ceil((size * picture.image.width) / picture.area.size)}px`}
                    alt=""
                    draggable={false}
                    className="absolute aspect-auto max-w-none"
                    style={placeOf(picture.area, picture.image)}
                />
            )}
            <AvatarFallback>
                <UserIcon className="size-1/2" />
            </AvatarFallback>
        </Avatar>
    );
}
