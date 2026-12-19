// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** The document with the changes of a row: values to set and fields to remove, by their JSON Pointer. */
exports.edited = (document, { set = {}, remove = [] }) => {
  const root = { document: JSON.parse(JSON.stringify(document)) };
  const find = path => {
    const steps = ['document', ...path.split('/').slice(1)].map(step => step.replaceAll('~1', '/').replaceAll('~0', '~'));
    const last = steps.pop();
    return [steps.reduce((at, step) => at[step], root), last];
  };
  for (const [path, value] of Object.entries(set)) {
    const [parent, name] = find(path);
    parent[name] = value;
  }
  for (const path of remove) {
    const [parent, name] = find(path);
    if (Array.isArray(parent)) parent.splice(Number(name), 1);
    else delete parent[name];
  }
  return root.document;
};

/** A function that knows these blocks, or none at all. */
exports.knows = known => known && (name => known.includes(name));
