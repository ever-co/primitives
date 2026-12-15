// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const ts = require('typescript');

// Compile the original typed scenarios against the published JavaScript surface.
module.exports = {
  process(source, fileName) {
    const { outputText, diagnostics } = ts.transpileModule(source, {
      fileName, reportDiagnostics: true,
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2023 },
    });
    if (diagnostics?.length) throw new Error(diagnostics.map(d => d.messageText).join('\n'));
    return { code: outputText };
  },
};
