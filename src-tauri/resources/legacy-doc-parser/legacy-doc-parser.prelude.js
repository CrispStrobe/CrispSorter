// SPDX-License-Identifier: MPL-2.0
//
// Host prelude for legacy-doc-parser.js in embedded engines (QuickJS and
// similar) that provide only the ECMAScript globals. Evaluate it once, as a
// classic script, before the bundle. Browsers and Node.js do not need it.
//
// The bundle runs synchronously: evaluating it installs
// globalThis.legacyDocExtractText(bytes: Uint8Array, options?: string) and
// globalThis.legacyDocParserApiVersion. It uses no timers, I/O or DOM.
(function (global) {
  'use strict';
  if (typeof global.self === 'undefined') global.self = global;
})(globalThis);
