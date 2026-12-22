# Images

The images users upload, like the cover of a book: how they are checked, reduced, stored, shown and deleted.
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

The folder's name is a new ULID for each upload, and its files are never overwritten: an address always gives the same
image, so browsers keep it for a year.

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

## Showing

`GET /items/{item}/images/{image}/{width}` (`item_images::show`) answers with a reduced image, as `image/webp`:

- another user's item is a `403`, whatever the image (`ItemPolicy::manage`), administrators included;
- an image that isn't the item's current one, or another width, is a `404`;
- `Cache-Control: private, max-age=31536000, immutable` lets the browser keep it, but no shared cache.

`savedImage` (`resources/js/lib/images.ts`) builds the `src`, `srcset` and `sizes` of an `<img>` from what the page
receives, so the browser loads the smallest file that is sharp enough. `imageSize` gives it its place on the page before
it loads.

## Interface

`ImageField` (`resources/js/components/image-field.tsx`) is the image of any form, by the [Images](design.md#images)
rule. It takes the chosen file, the saved image and what to do when they change, and knows nothing of items either.
`ItemImage` (`resources/js/components/items/item-image.tsx`) shows the image of a card, or a grey square.

## Tests

**A test that saves, deletes or seeds images starts with `let _disk = storage::fake("local")?;`.** Tests roll their
database back, not their files: without the fake, the seeder writes in the checkout's real `images/`, and the dev
toolbar's shortcuts empty it. `tests/item_images.rs` covers the files, the routes and the refusals;
`resources/js/lib/images.test.ts`, what the browser checks.

## Demo data

Three items of the [demo data](dev-toolbar.md#demo-data) have a cover, saved by the same function as a form's. The files
are in `database/seeders/images/`, 800 px at most, compiled into the binary. Every one is under a free license: a new
one needs its title, author, source and license in `LICENSES.md`, beside them.
