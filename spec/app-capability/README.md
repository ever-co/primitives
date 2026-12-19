# What a target offers

An app names its needs in [its document](../app-spec/README.md). A target names what it offers in a report. The comparison says whether the app can run there, and what happens for each need. The codes of its issues, with level and sentence, are in [rules.json](../app-spec/rules.json).

In the [examples](vectors/comparisons.json) each row compares a document with one of the named reports. [More reports](vectors/reports.json) show which can be read.

## Report

Only `kind` is required. A field with the value `null` is not there. Fields that a reader does not know are kept, but a known field of a wrong type makes the whole report unreadable. Amounts are not negative.

| Field | Value |
| --- | --- |
| `target` | Name of the target, for `fits` |
| `kind` | `edge-cloud`, `kubernetes`, `node`, `local` or another name. It chooses the changes of the document under `targets` |
| `forms` | The forms that run there: `container`, `worker`, `static` |
| `helpers` | The forms beside which the target can run more containers for the same app |
| `needs.<type>` | What it offers for one type of need, see below |
| `domain` | `own`, `wildcard` and `freeAddress`: whether an app can have such an address |
| `plan` | `name`, and the limits `workers`, `cpuMs`, `requestsPerDay`, `schedules`, `bundleBytes`, `startMs`, `memoryMb` and `timerCallsPerMinute` |
| `assets` | `files` and `fileBytes`: how many static files an app may have, and how large one may be |
| `regions` | Names of regions |
| `gradualStart` | Whether a new version can get a part of the requests first |
| `services` | Whether an app can send mail (`mail`) and get mail (`mailIn`), `eventRetries`, how a `websocket` is kept (`relay`, `maxLife`), and how a `requestBody` arrives (`streamed`, `collected`) |
| `privateNetwork` | Whether nobody can reach an app there without the platform |
| `checkedAt` | When the report was made |

| Field of a need | Value |
| --- | --- |
| `available` | Whether the target has it. Without `true` it does not |
| `engines` | Engines of a database, the best one first |
| `versions` | The newest version of each engine. The engine of a cache is `redis` |
| `extensions` | The extensions of each engine |
| `options` | The values that the target offers for `consistency`, `metric`, `deadLetter` and `public` |
| `limits` | `maxObjectMb`, `maxRetries`, `dimensions` and others |
| `region` | `kept`, `preferred` or `none`: whether the data stays in the chosen region |

What a report does not say is not offered. A limit that it does not say does not exist.

## Comparison

The document is first resolved for the `kind` of the target and the environment. Places in the answer are places of the document itself. Only fields with the right type are read. A document with mistakes has to be refused before.

1. If the document says `supported: false` for the kind, the only issue is `target_excluded`.
2. The form is the first one of `runtime` and its `alternatives`, in the order of the document, that is in `forms`. If there is none, `runtime/form` has `form_unavailable`.
3. A container that runs beside the app is a helper. In the form `container` each component is one, except the primary web component. This is the one with the name `domains.primaryComponent`, or else the first with the role `web`. In the form `worker` or `static` each component is a helper. If another form of the app is `container`, the primary web component is left out, because it is the app itself there. If the chosen form is not in `helpers`, each helper has `form_unavailable`.
4. `limits` of a worker are compared with `cpuMs` and `memoryMb` of the plan, and the number of schedules that are not switched off with `schedules`. More than the target allows is `limit_above_target`.
5. `access.signIn.mode: headers` needs `privateNetwork: true`, and the kind is not `local`. Otherwise somebody else could send these headers, and it is `sign_in_mode_unavailable`.
6. `mail.sends` needs the service `mail`, and `mail.receives` needs `mailIn`. Without it there is the warning `service_unavailable`.
7. The entries of `dependencies` come before those of `needs`: `postgres` is a database with this engine, `redis` a cache, and `objectStorage` are files. The types `app` and `outbound` are not compared.

For each need:

1. A database gets the first engine, in the order of the app, that the target has and with which everything fits. `any` stands for all engines of the target in their order. If none fits, the issues are those of the first one that the target has. If it has none, it is `sql_engine_unavailable`.
2. Any other need that is not available is `need_unavailable`. `state` and `steps` live inside a worker, so they are also not available in another form. `form` says so when this is the only reason.
3. What the target has must fit: each extension and the version for the engine, the options, and the limits `maxObjectMb`, `maxRetries` and `dimensions`. A version is at least the wanted one if its numbers are, part by part. A part that is missing is 0, and a version with anything but digits and points never fits. An option passes if the document does not name it, or names `eventual` or `false`, which ask for nothing. Everything else is `need_option_missing`.
4. In the form `container` the engine `sqlite` fits only if no component has more than one copy, because all of them would share one file. Otherwise each such component has `sqlite_one_copy`, once for all databases.
5. A need without an issue is `new`, with its engine and region. If it has issues and allows an own resource with `external: allowed`, it is `external`. If it is `optional`, it is `off`. In both cases the issues are dropped.

### What is settled stays

The check runs again for an app that is installed. `settled` says what it has on this target: for a need with this name and type, `how` and `engine` from an earlier answer. A need whose type has changed is a new one. For the other targets everything is new.

1. `new` stays new. Only its engine is looked at. If that does not fit any more, its issues are reported, and neither another engine nor `external` or `off` takes its place. The data would stay behind. If the target does not offer this engine any more, or the app does not work with it any more, it is `settled_engine_unavailable`.
2. `external` stays while the document says `external: allowed`, and `off` while it says `optional: true`. The report does not matter. Otherwise the need is like a new one.

An error means that the app cannot run there. Then `fits` names the other targets without an error, in the order in which they were given. A target without a name is left out.

The numbers in `limit_above_target` are whole. The wanted one is rounded up, the offered one down, and neither is shown above 4,294,967,295. An issue repeats no other value of the document.
