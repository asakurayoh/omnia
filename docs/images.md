# Images

The images users upload, like the cover of a book: how they are checked, reduced, stored, shown, made again and deleted.
[Items](items.md) have one each, optional, and so do the [entities](entities.md) whose type [allows
it](entity-types.md#allowing-an-image) and [users](profile.md#the-picture). Items and entities can have several more in
[galleries](#galleries). Everything about files is in `src/actions/images.rs`, which knows nothing of any of them.

## Files

Each image has its own folder, `images/{id}/`, on the framework's default disk (`FILESYSTEM_DISK`, by default `local`:
`storage/app/private/`), never on the `public` one:

| File | What |
| --- | --- |
| `original.jpg`, `.png`, `.webp` or `.avif` | The file exactly as uploaded, metadata included. No route serves it; it is there to make other reduced images from |
| `128.webp`, `256.webp`, `384.webp` | The reduced images that pages show, by their width in pixels (`WIDTHS`): a card or a form shows an image 128 px wide, 88 on a phone, on screens of density 1, 2 and 3. The [page of an item](items.md#the-page-of-an-item) or [of an entity](entities.md#the-page-of-an-entity) shows it 260 px wide, and a tile of [the grid](items.md#list-or-grid) about 130 to 290 px wide, by the window |
| `1280.webp` | The [larger image](#the-larger-image), which a page loads only once it's opened |

The reduced images are lossy WebP, quality 80, in the original's proportions. An original narrower than a width isn't
enlarged: that file keeps the original's width. `1280.webp` is also narrower when the image would be too high for WebP
(16,383 px) at that width, so the other widths alone decide what is refused. The reduced images hold no metadata, so a
photo's place and date stay in the original, and a photo that a phone marks as turned (EXIF orientation), or an AVIF
that asks to be turned or mirrored, is made upright before it is reduced. An animated WebP gives its first frame.

The folder's name is a new ULID for each upload, so another image always has another address, and browsers keep each one
for a year. The original is never overwritten. The reduced images are replaced only when they are
[made again](#making-the-reduced-images-again): raising the version in their address then makes browsers load them.

## Data

A model keeps its image in a nullable `jsonb` column, as an `Image` (`src/models/image.rs`):

```json
{ "id": "01J…", "extension": "jpg", "width": 800, "height": 1200 }
```

`width` and `height` are the original's, once upright. The pages receive `id`, `width` and `height` only
(`Image::for_page`).

The images of a gallery have the same shape, in a list, among the `values` of the item or the entity: see
[Galleries](#galleries).

## What is accepted

| Refused, in this order | Key, on `image` |
| --- | --- |
| Anything but a JPEG, a PNG, a WebP or an AVIF, by its content: neither its name nor its declared type counts. An animated AVIF (`ftypavis`) and a HEIC are refused here | `errors.image_type` |
| More than 10 MB (10,240 KB) | `errors.image_size` |
| More than 64 million pixels, read from its header before decoding, so that a small file can't fill the memory; a damaged or cut file; a reduced image too high for WebP (16,383 px) | `errors.image_unreadable` |

The form checks the type, the weight, the pixels and that the browser can read the image before sending, with the same
messages (`resources/js/lib/images.ts`); the server checks everything again. A browser shows what it can of a cut JPEG,
so only the server refuses it, when the form is saved. The framework refuses any form over 16 MB with a `413`.

Decoding and reducing run on a blocking thread, with the `image` and `webp` crates, and `heifer` for AVIF. `Cargo.toml`
optimizes them in development too, where a photo would otherwise take many seconds.

`heifer` is written in Rust without `unsafe`, so reading AVIF takes nothing more to build or to run Omnia. `image` would
need `dav1d`, a C library. `heifer` also turns and mirrors the image, converts its colours to sRGB when it knows
their profile, or keeps them as they are, and holds the image data to the limit of pixels when the header lies. It is
young: `Cargo.toml` pins its exact version. Before raising it, read its changelog, then run
`ddev cargo test --test item_images`.

## Saving

A form sends `image`, the file, or `remove_image`; `ImageChange::from_form` reads both. Neither keeps the image, and a
file wins over `remove_image`. A form with a file is multipart, where every field is text, so `values` is then JSON text
in a single field; `forms::values` (`src/support/forms.rs`) reads it either way.

The form that [copies](items.md#copying-an-item) an item or an entity sends `copy_image_from`, the original's id,
instead of uploading its image again. A file wins over it. The new row gets the image the original has when the form is
sent, with its own files in its own folder (`ImageChange::Copy`), so deleting one never breaks the other:

- **Who can copy it:** only the owner, for an item's; everyone, for an entity's. `image_to_copy`, in `actions::items`
  and `actions::entities`, looks for the original among those the user sees.
- **Refused:** an original that doesn't exist, that belongs to someone else, that has no image or, for an entity, that
  is of another type, always with `errors.image_to_copy` on `image`, so the answer never says which.
- **Locked:** the original's row, for share, until the transaction ends, so its files can't be deleted while they're
  copied. It's locked where an edit locks its own row, in the [order of the
  locks](entities.md#titles-made-of-other-entities).
- **Lost files:** a file that the original lacks is left out of the copy too, and logged as a warning.

`images::apply` makes the change within the transaction that writes the row, and returns the image to write, with
`added`, `replaced` or `removed`, which `images::logged` turns into the property of the [activity
log](activity-log.md)'s entry. Files can't be rolled back, so:

- check everything else first, an entity's [duplicate](entities.md#duplicates) included: a refused form then makes no
  file;
- the files of a new image, copied or not, are deleted if the transaction rolls back;
- those of the previous image are deleted only once it commits (`db::after_commit`); if that fails, the error is logged
  and the files stay behind;
- lock the row before reading its image: two edits at once would otherwise leave the files of one behind.

### From an assistant

An [AI assistant](mcp.md#writing-in-two-steps) gives the web address of an image, which Omnia downloads (10 MB at most),
or its file in Base64 (8 MB, which stays under the 12 MB of its message). `images::check` checks it like a form's when
the changes are prepared, without saving it. It then waits in `assistant-reviews/{review}/`, apart from `images/`, until
the review is confirmed, which saves it as above, or expires.

## Galleries

A property of the [`gallery` kind](item-types.md#the-maximum-of-a-gallery) holds several images, in their order:

```json
{ "01J…": [{ "id": "01J…", "extension": "jpg", "width": 800, "height": 1200 }] }
```

Only images have an `extension`, so `gallery_images` (`src/models/gallery.rs`) and the queries of `Records` find them
among the values without the properties of the type. `Item::images` and `Entity::images` give the image of the row, then
those of its galleries: **use them wherever all the files of a row matter**.

### Sending them

A form over 16 MB is refused, so the images don't go with it:

1. **Each is sent on its own** as soon as it's chosen, to `POST /sent-images` (`sent_images::store`), as the file
   `image`. It's [checked](#what-is-accepted) and reduced like any other. The answer is JSON: its `id`, `width` and
   `height`.
2. **It waits in `sent_images`** (`SentImage`), with its user and its `Image`. No route serves it: the form shows the
   file that the browser has.
3. **The form sends the ids** of a gallery, in their order, as the value of the property: `["01J…", "01J…"]`.

`Galleries::hold` and `Galleries::checked` (`src/actions/galleries.rs`) decide what a gallery accepts:

| Accepted | What becomes of its files |
| --- | --- |
| An image that the same gallery of the row already has | They stay |
| One that waits, sent by the same user (`SentValues::sender`). A single gallery gets it | They stay, and it no longer waits |
| One of the same gallery of the item or the entity `copy_galleries_from`, with the [rules of `copy_image_from`](#saving) | They are copied to a folder of its own |

| Refused | Error on | Key |
| --- | --- | --- |
| Any other id. The answer never says whether the image is gone or someone else's | `values.{property}.{position}` | `errors.image_gone` |
| An id twice, or anything but an id | The same | `errors.invalid` |
| An image that waits, when the gallery would be over its maximum. The others can stay, move and go, and a copy keeps them all | `values.{property}` | `errors.gallery_full_one`, `errors.gallery_full_other` |

### Neither lost nor left behind

`Galleries::apply` makes the change in the transaction that writes the row, once everything else is checked, by the
[rules of a single image](#saving). A refused or a failed save leaves what was sent waiting, so the form can send it
again. `Galleries::hold` locks the rows of `sent_images` that it reads, after the item or the entity: two saves at once
can't both take an image, nor can `prune` delete one being saved.

What no form saves is deleted by `galleries::prune`, a daily [scheduled task](help/en/server-reference.md#processes),
once it's a day old. Without its user, an image stays in the table (`null_on_delete`) until then, or its files would be
left behind.

`tests/galleries.rs` covers all this, and `tests/concurrent_saves.rs` compares the disk with the database after saves, a
deletion and `prune` at the same time.

## Deleting

The database's cascades don't delete files. Whatever deletes rows that have images reads those images first, in the same
transaction, and gives them to `images::delete_after_commit`:

- removing an image from a gallery (`Galleries::apply`), or deleting the gallery itself from a type
  (`SavedProperties::deleted_images`, see [deleting a gallery](item-types.md#deleting-a-gallery));
- deleting an item (`actions::items::delete`) or [several at once](items.md#several-items-at-once)
  (`actions::items::delete_many`);
- deleting an item type, whose items go by cascade (`actions::item_types::delete`, with `Item::images_of`);
- deleting an entity (`actions::entities::delete`), merging it into another one (`actions::entities::merge`) or deleting
  an entity type (`actions::entity_types::delete`, with `Entity::hold_images_of` and `Entity::gallery_images_of`);
- no longer allowing an image for an entity type (`actions::entity_types::update`), which empties `entities.image`. The
  galleries stay.

**No action deletes a user.** One that does must delete their own image and those of their items the same way, those of
their galleries included (`Item::images`): the items go by cascade too. Entities belong to nobody, and stay.

The dev toolbar's **Reset** and **Fill with demo data** empty `images/`. `ddev laravel migrate:fresh` doesn't: delete
`storage/app/private/images/` by hand if the leftovers bother you.

## Making the reduced images again

`images:regenerate` makes the reduced images of every image again, those of galleries and those that [wait for their
form](#sending-them) included, from the originals, when some are lost or when the way they are made changes:

```sh
ddev laravel images:regenerate
```

It deletes those of widths that are no longer in `WIDTHS`, and leaves the originals and the database as they are, so it
records nothing in the activity log. It reports each original that is missing or can't be read, with its item, its
entity or its user, leaves the reduced images of that one, and goes on; it then ends with status `1`.

It can run while Omnia is in use. `regenerate_image`, in `actions::items`, `actions::entities` and
`actions::profile_pictures`, locks the row, reads its image, then calls `images::regenerate`. `regenerate_gallery_image`
does the same for each image of its galleries, one lock at a time. An edit or a deletion of that row waits until its
image is done, usually well under a second. Files are deleted only once such a change is committed: so an image replaced
or removed meanwhile isn't reported, and no deleted folder comes back. Each file is replaced at once: `storage::put`
writes under a temporary name, then moves it into place.

### Changing how they are made

For other widths, another format or another quality:

1. Change `src/actions/images.rs`, and `widths` and `largest` in `resources/js/lib/images.ts` to match `WIDTHS`.
2. When the images of a width that stays change, raise `version` in `resources/js/lib/images.ts`. It is in every address,
   as `?v=1`, so browsers load the new images instead of those they keep. A width that is only added or removed doesn't
   need it: its address is its own.
3. For another format, make `delete_other_widths` (`src/actions/images.rs`) delete the files of the previous one: it
   only deletes the `.webp` files of other widths.
4. Update the file names and widths under [Files](#files), and in the `--exclude` options of
   [Back up the images](help/en/backup.md#back-up-the-images), in both languages. Never exclude `*.webp`: an original
   can be one.
5. Keep `images:regenerate` in the steps of [Update Omnia](help/en/install.md#update-omnia), in both languages, between
   the tables and the start. With a new `version`, also remove from that step that it can run after the start: Omnia
   would give browsers the old images under the new addresses, which they keep for a year.

## Showing

Three routes answer with a reduced image, as `image/webp`:

| Route | Handler | Who |
| --- | --- | --- |
| `GET /items/{item}/images/{image}/{width}` | `item_images::show` | The item's owner; anyone else gets a `403`, whatever the image (`ItemPolicy::manage`), administrators included |
| `GET /entities/{entity}/images/{image}/{width}` | `entity_images::show` | Every signed-in user, as for the entity |
| `GET /profile/images/{image}/{width}` | `profile_images::show` | The user whose image it is; anyone else gets a `404`, administrators included |

All answer through `reduced_images::respond` (`src/support/reduced_images.rs`):

- an image that the row doesn't have now, as its own or in a gallery, or another width, is a `404`, and so is a file that
  is missing, like that of a width added since. No browser keeps that answer: the image shows once it's [made
  again](#making-the-reduced-images-again);
- `Cache-Control: private, max-age=31536000, immutable` lets the browser keep it, but no shared cache.

`savedImage` (`resources/js/lib/images.ts`) builds the `src`, `srcset` and `sizes` of an `<img>` from what the page
receives, so the browser loads the smallest file that is sharp enough for `sizes`, by default the width of a card, and
never `1280.webp`. It adds the [version](#changing-how-they-are-made), which the route ignores. `imageSize` gives it its
place on the page before it loads.

### The larger image

`useLargerImages` (`resources/js/components/larger-image.tsx`) opens an image over the page, by the
[Images](design.md#images) rule. It takes the images that lead to each other, and gives what opens one of them and the
dialog to render once:

| Used by | Its images |
| --- | --- |
| `ItemList` | Those of the items of the page of the list, without the items that have none |
| `Gallery` | All of its own, those behind the **+6** tile included |
| `PageImage`, on the page of an item or of an entity | That one alone |

- **`savedImage` gives the address of `1280.webp` apart,** in `larger`, so that no `<img>` of a page has it.
  `imageAttributes` gives an `<img>` everything else.
- **It loads only once the image is opened.** Until then, the dialog shows the reduced image that the page already has,
  with the same `srcset` and `sizes`.
- **When it can't load,** like that of an image saved before that width existed, the widest reduced image shows. So it
  does for an original at most 384 px wide, for which `larger` is left out.

## Interface

`ImageField` (`resources/js/components/image-field.tsx`) is the image of any form, by the [Images](design.md#images)
rule. It takes the chosen file, the saved image and what to do when they change, and knows nothing of items either. With
`area` and `onAreaChange`, the user also moves and resizes a frame over the image, its visible area (`AreaCropper`,
the only file that uses UI SDK's experimental image cropper). A chosen file is then reduced to 384 px wide in the
browser first, like a saved one, so that an arrow key moves the frame as far over any image. It takes a file dropped
anywhere on the dialog around it, or, with `onAreaChange`, only on its box or its image. It listens on that DOM element
(`useFileDrop`): with React's events, a file dropped on the form of an entity opened from an item's form would also
change the item's image, since that form is inside the item's in the React tree. It ignores an image dragged from the
page itself, which browsers also give as a file. `PictureCard` shows it on the profile. `ValuesDialog` shows it for an
item, and for an entity whose type allows an image. `ItemImage` (`resources/js/components/items/item-image.tsx`) shows
the image of a card or of a page, or, without one, the grey rectangle of `MissingImage`
(`resources/js/components/missing-image.tsx`). An entity's image shows in its form and on
[its page](entities.md#the-page-of-an-entity).

`GalleryField` (`resources/js/components/items/gallery-field.tsx`) is the field of a gallery. It reads the files as soon
as they're chosen, sends them one after the other (`sendImage`, in `resources/js/lib/send-image.ts`), and keeps their
previews: the form only holds the images that the server has. It stops sending when the form closes. The files dropped
on it are its own: it handles their events first, and `ImageField` leaves alone those already handled
(`defaultPrevented`). `Gallery` (`resources/js/components/gallery.tsx`) shows a gallery on a card, where `shownInRow`
(`resources/js/lib/galleries.ts`) says how many images fit in the row, and on a page.

## Tests

**A test that saves, deletes or seeds images starts with `let _disk = storage::fake("local")?;`.** Tests roll their
database back, not their files: without the fake, the seeder writes in the `storage/` that every test shares, in
`tests/fixtures/app/` (see [tests](installation.md#everyday-commands)), and the dev toolbar's shortcuts empty it.
`tests/item_images.rs` covers the files, the routes, the refusals and the command, `tests/entity_images.rs` what is
particular to entities, `tests/profile_pictures.rs`, to users, and `resources/js/lib/images.test.ts`, what the browser
checks.

No crate here writes AVIF, so its tests read the small files of `tests/fixtures/images/`, made with `avifenc` (libavif),
and `heif-enc` (libheif) for the HEIC.

## Demo data

Three items of the [demo data](dev-toolbar.md#demo-data) have a cover, and one author, David Revoy, a portrait, all
saved by the same functions as a form's. **Ada & Zangemann** and **Pepper&Carrot, Book 3** also have a **Photos**
gallery of ten images, which `demo_data` cuts out of these files. The files are in `database/seeders/images/`, 800 px at
most, compiled into the binary. Every one is under a free license: a new one needs its title, author, source and license
in `LICENSES.md`, beside them.
