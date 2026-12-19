# @ever-co/app-package

Write the files of a built web app so that the same files always give the same bytes, and read such an archive without trusting it. The package works on bytes in memory. It opens no file and no connection.

```ts
import { readArchive, writeArchive, type PackageFile } from '@ever-co/app-package';

const text = (path: string, content: string): PackageFile => ({ path, bytes: new TextEncoder().encode(content) });

const written = writeArchive([text('main.js', 'export default 1;\n'), text('lib/a.js', '')], { code: true });
if (!written.ok) throw new Error(written.issues.map(issue => `${issue.path}: ${issue.reason}`).join('\n'));

const read = readArchive(written.archive, { files: 2, bytes: written.archive.length }, { code: true });
if (read.ok) console.log(read.files.map(file => file.path)); // ['lib/a.js', 'main.js']
```

`writeArchive` names every issue of the input at once, in the order of the paths. `readArchive` stops at the first one. It accepts an archive only if `writeArchive` would have written it and if it has the number of files and bytes that you state. Take these numbers from the signed part of the package. Until it answers `ok`, write nothing to a disk. Then write only below a new empty folder.

An issue has a `code` for programs and a `reason` that says more. The code is `package_unsafe`, `path_too_long` or `not_ascii`. With `code: true` every file except a WebAssembly module must be ASCII. The archive is not compressed.

## Sorted JSON

```ts
import { readSortedJson, writeSortedJson } from '@ever-co/app-package';

const bytes = writeSortedJson({ name: 'notes', files: 2 })!;
new TextDecoder().decode(bytes); // {"files":2,"name":"notes"}
readSortedJson(bytes); // { files: 2, name: 'notes' }
```

`writeSortedJson` gives one form to each value, so that a digest over it means the value. It answers null for a value that readers would not all read alike, such as a number beyond 9,007,199,254,740,991. `readSortedJson` answers undefined for any text that is not in this form.

See the [rules and examples](https://github.com/ever-co/primitives/tree/develop/spec/app-package).
