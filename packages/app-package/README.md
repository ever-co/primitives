# @ever-co/app-package

Pack a built web app so that the same files always give the same package, named by one digest, and read such a package without trusting it. This package works on bytes in memory. It opens no file and no connection.

```ts
import { readPackage, writePackage } from '@ever-co/app-package';

const bytes = (content: string) => new TextEncoder().encode(content);

const written = await writePackage({
  name: 'notes',
  version: '1.4.0',
  form: 'worker',
  build: { strategy: 'app', repeatable: true },
  spec: bytes('version: 2\nkind: app\nname: notes\n'),
  worker: [{ path: 'index.js', bytes: bytes('export default {};\n') }],
  assets: [{ path: 'logo.svg', bytes: bytes('<svg xmlns="http://www.w3.org/2000/svg"/>') }],
  migrations: [{ path: 'db/0001_init.sql', bytes: bytes('CREATE TABLE note (id int);\n') }],
});
if (!written.ok) throw new Error(written.issues.map(issue => `${issue.path}: ${issue.reason}`).join('\n'));

const read = await readPackage(written.digest, written.manifest, written.blobs);
if (read.ok) console.log(read.config.assets?.files[0]?.type); // image/svg+xml
```

Store `manifest` and every entry of `blobs` in a registry. The digest of the manifest is the name of the package, and it is what you sign. To read a package, start with a digest that you trust. `readManifest` lists the parts with their sizes, so you can refuse a part that is too large before you fetch it. Pass the fetched parts to `readPackage` by their digest. It answers `ok` only if every byte is what the digest covers.

`config` describes the app and each of its files: form, version, commit, facts of the build, sizes, digests and media types. Put no time and no name of a packer or computer into it, because the same source must give the same digest anywhere. `marks` declares the files that hold the place of a value which differs per installation. This package does not fill them.

The path of a migration starts with the name of its database. A migration is `expand` unless its first line is `-- ever: contract` or you pass that phase.

## Archives

```ts
import { readArchive, writeArchive, type PackageFile } from '@ever-co/app-package';

const file = (path: string, content: string): PackageFile => ({ path, bytes: new TextEncoder().encode(content) });

const written = writeArchive([file('main.js', 'export default 1;\n'), file('lib/a.js', '')], { code: true });
if (!written.ok) throw new Error(written.issues.map(issue => `${issue.path}: ${issue.reason}`).join('\n'));

const read = readArchive(written.archive, { files: 2, bytes: written.archive.length }, { code: true });
if (read.ok) console.log(read.files.map(file => file.path)); // ['lib/a.js', 'main.js']
```

`writeArchive` names every issue of the input at once, in the order of the paths. `readArchive` stops at the first one. It accepts an archive only if `writeArchive` would have written it and if it has the number of files and bytes that you state. Take these numbers from the signed part of the package. Until it answers `ok`, write nothing to a disk. Then write only below a new empty folder.

An issue has a `code` for programs and a `reason` that says more. The code is `package_unsafe`, `path_too_long`, `not_ascii` or `migration_mark`. With `code: true` every file except a WebAssembly module must be ASCII. The archive is not compressed.

## Manifest and index

```ts
import { mediaTypeOf, readIndex, readManifest, type PackageForm } from '@ever-co/app-package';

async function partsOf(indexDigest: string, fetch: (digest: string) => Promise<Uint8Array>, form: PackageForm) {
  const index = await readIndex(indexDigest, await fetch(indexDigest));
  const chosen = index.ok ? index.packages.find(entry => entry.form === form) : undefined;
  if (!chosen) return null;
  const manifest = await readManifest(chosen.digest, await fetch(chosen.digest));
  return manifest.ok ? manifest.parts : null;
}

mediaTypeOf('css/site.css'); // 'text/css; charset=utf-8'
```

A package lies in an ordinary registry as a manifest that names its parts by digest. Give the digest that you trust, and fetch the parts only after the manifest has been read. `readManifest` refuses a manifest with another digest, in another notation or with a part that is not known.

An app may be built in several forms, for example as code for an edge runtime and as a container. `writeIndex` binds these packages into one index, in the order of preference, and refuses packages of different apps or versions. `mediaTypeOf` gives the media type of a static file from the ending of its path.

## Sorted JSON

```ts
import { readSortedJson, writeSortedJson } from '@ever-co/app-package';

const bytes = writeSortedJson({ name: 'notes', files: 2 })!;
new TextDecoder().decode(bytes); // {"files":2,"name":"notes"}
readSortedJson(bytes); // { files: 2, name: 'notes' }
```

`writeSortedJson` gives one form to each value, so that a digest over it means the value. It answers null for a value that readers would not all read alike, such as a number beyond 9,007,199,254,740,991. `readSortedJson` answers undefined for any text that is not in this form.

See the [rules and examples](https://github.com/ever-co/primitives/tree/develop/spec/app-package).
