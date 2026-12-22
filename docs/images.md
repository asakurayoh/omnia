# Images

The images users upload, like the cover of a book: how they are checked, reduced, stored, shown, made again
and deleted.
[Items](items.md) have one each, optional. Everything about files is in `src/actions/images.rs`, which knows nothing of
items, so that another model can have images too.

## Files

Each image has its own folder, `images/{id}/`, on the framework's default disk (`FILESYSTEM_DISK`, by default `local`:
`storage/app/private/`), never on the `public` one:

| File | What |
| --- | --- |
| `original.jpg`, `.png` or `.webp` | The file exactly as uploaded, metadata included. No route serves it; it is there to make other reduced images from |
| `128.webp`, `256.webp`, `384.webp` | The reduced images that pages show, by their width in pixels (`WIDTHS`): a card shows an image 128 px wide, 88 on a phone, on screens of density 1, 2 and 3 |

The reduced images are lossy WebP, quality 80, in the original's proportions. An original narrower than a width isn't
enlarged: that file keeps the original's width. They hold no metadata, so a photo's place and date stay in the original,
and a photo that a phone marks as turned (EXIF orientation) is turned before it is reduced. An animated WebP gives its
first frame.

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

## What is accepted

| Refused, in this order | Key, on `image` |
| --- | --- |
| Anything but a JPEG, a PNG or a WebP, by its content: neither its name nor its declared type counts | `errors.image_type` |
| More than 10 MB (10,240 KB) | `errors.image_size` |
| More than 64 million pixels, read from its header before decoding, so that a small file can't fill the memory; a damaged or cut file; a reduced image too high for WebP (16,383 px) | `errors.image_unreadable` |

The form checks the type, the weight, the pixels and that the browser can read the image before sending, with the same
messages (`resources/js/lib/images.ts`); the server checks everything again. A browser shows what it can of a cut JPEG,
so only the server refuses it, when the form is saved. The framework refuses any form over 16 MB with a `413`.

Decoding and reducing run on a blocking thread, with the `image` and `webp` crates. `Cargo.toml` optimizes them in
development too, where a photo would otherwise take many seconds.

## Saving

A form sends `image`, the file, or `remove_image`; `ImageChange::from_form` reads both. Neither keeps the image, and a
file wins over `remove_image`. A form with a file is multipart, where every field is text, so `values` is then JSON text
in a single field; `forms::values` (`src/support/forms.rs`) reads it either way.

`images::apply` makes the change within the transaction that writes the row, and returns the image to write, with
`added`, `replaced` or `removed` for the [activity log](activity-log.md). Files can't be rolled back, so:

- check everything else first: a refused form then makes no file;
- the files of a new image are deleted if the transaction rolls back;
- those of the previous image are deleted only once it commits (`db::after_commit`); if that fails, the error is logged
  and the files stay behind;
- lock the row before reading its image: two edits at once would otherwise leave the files of one behind.

## Deleting

The database's cascades don't delete files. Whatever deletes rows that have images reads those images first, in the same
transaction, and gives them to `images::delete_after_commit`:

- deleting an item (`actions::items::delete`);
- deleting an item type, whose items go by cascade (`actions::item_types::delete`, with `Item::images_of`).

**No action deletes a user.** One that does must delete the images of their items the same way: these go by cascade too.

The dev toolbar's **Reset** and **Fill with demo data** empty `images/`. `ddev laravel migrate:fresh` doesn't: delete
`storage/app/private/images/` by hand if the leftovers bother you.

## Making the reduced images again

`images:regenerate` makes the reduced images of every image again from the originals, when some are lost or when the way
they are made changes:

```sh
ddev laravel images:regenerate
```

It deletes those of widths that are no longer in `WIDTHS`, and leaves the originals and the database as they are, so it
records nothing in the activity log. It reports each original that is missing or can't be read, with its item, leaves
the reduced images of that one, and goes on; it then ends with status `1`.

It can run while Omnia is in use. `actions::items::regenerate_image` locks the item's row, reads its image, then calls
`images::regenerate`. An edit or a deletion of that item waits until its image is done, usually well under a second.
Files are deleted only once such a change is committed: so an image replaced or removed meanwhile isn't reported, and
no deleted folder comes back. Each file is replaced at once: `storage::put` writes under a temporary name, then moves it
into place.

### Changing how they are made

For other widths, another format or another quality:

1. Change `src/actions/images.rs`, and `widths` in `resources/js/lib/images.ts` to match `WIDTHS`.
2. Raise `version` in `resources/js/lib/images.ts`. It is in every address, as `?v=1`, so browsers load the new images
   instead of those they keep.
3. For another format, make `delete_other_widths` (`src/actions/images.rs`) delete the files of the previous one: it
   only deletes the `.webp` files of other widths.
4. Update the file names and widths under [Files](#files), and in the `--exclude` options of
   [Back up the images](help/en/backup.md#back-up-the-images), in both languages. Never exclude `*.webp`: an original
   can be one.
5. Add `images:regenerate` to the steps of [Update Omnia](help/en/install.md#update-omnia), in both languages, between
   the tables and the start. Started first, Omnia would give browsers the old images under the new addresses, which they
   keep for a year.

## Showing

`GET /items/{item}/images/{image}/{width}` (`item_images::show`) answers with a reduced image, as `image/webp`:

- another user's item is a `403`, whatever the image (`ItemPolicy::manage`), administrators included;
- an image that isn't the item's current one, or another width, is a `404`;
- `Cache-Control: private, max-age=31536000, immutable` lets the browser keep it, but no shared cache.

`savedImage` (`resources/js/lib/images.ts`) builds the `src`, `srcset` and `sizes` of an `<img>` from what the page
receives, so the browser loads the smallest file that is sharp enough. It adds the
[version](#changing-how-they-are-made), which the route ignores. `imageSize` gives it its place on the page before
it loads.

## Interface

`ImageField` (`resources/js/components/image-field.tsx`) is the image of any form, by the [Images](design.md#images)
rule. It takes the chosen file, the saved image and what to do when they change, and knows nothing of items either.
`ItemImage` (`resources/js/components/items/item-image.tsx`) shows the image of a card, or a grey square.

## Tests

**A test that saves, deletes or seeds images starts with `let _disk = storage::fake("local")?;`.** Tests roll their
database back, not their files: without the fake, the seeder writes in the checkout's real `images/`, and the dev
toolbar's shortcuts empty it. `tests/item_images.rs` covers the files, the routes, the refusals and the command;
`resources/js/lib/images.test.ts`, what the browser checks.

## Demo data

Three items of the [demo data](dev-toolbar.md#demo-data) have a cover, saved by the same function as a form's. The files
are in `database/seeders/images/`, 800 px at most, compiled into the binary. Every one is under a free license: a new
one needs its title, author, source and license in `LICENSES.md`, beside them.
