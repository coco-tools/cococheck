/*
 * Let long rule names like `no_description_terminal_punctuation` wrap after an underscore in the
 * table of contents, instead of in the middle of a word. CSS cannot add break opportunities at a
 * chosen character, so this adds a `<wbr>` after every underscore.
 */

function breakAfterUnderscores() {
  for (const code of document.querySelectorAll(".md-nav--secondary code:not([data-wbr])")) {
    code.dataset.wbr = "";
    const parts = code.textContent.split(/(?<=_)/);
    if (parts.length > 1) {
      code.replaceChildren(
        ...parts.flatMap((part, index) => (index ? [document.createElement("wbr"), part] : [part])),
      );
    }
  }
}

// `document$` emits on the first load and after every instant navigation.
if (typeof document$ !== "undefined") {
  document$.subscribe(breakAfterUnderscores);
} else {
  document.addEventListener("DOMContentLoaded", breakAfterUnderscores);
}
