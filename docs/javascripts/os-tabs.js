/*
 * Select the tab of the reader's operating system in tabs labeled "Linux", "macOS", and "Windows",
 * like the installation commands. A tab the reader selected before takes precedence: the theme
 * remembers it and selects it in all tabs with the same label. The detected tab is not remembered,
 * so the detection runs again on every page.
 */

const OS_LABELS = ["Linux", "macOS", "Windows"];

function detectOs() {
  const platform = (
    navigator.userAgentData?.platform ||
    navigator.platform ||
    navigator.userAgent
  ).toLowerCase();
  if (platform.includes("win")) {
    return "Windows";
  }
  if (platform.includes("mac")) {
    return "macOS";
  }
  if (platform.includes("linux")) {
    return "Linux";
  }
  return undefined;
}

function selectOsTab() {
  const remembered = (typeof __md_get === "function" && __md_get("__tabs")) || [];
  if (remembered.some((label) => OS_LABELS.includes(label))) {
    return;
  }
  const os = detectOs();
  if (!os) {
    return;
  }
  for (const label of document.querySelectorAll(".tabbed-set > .tabbed-labels > label")) {
    const input = document.getElementById(label.htmlFor);
    if (label.textContent.trim() !== os || !input || input.checked) {
      continue;
    }
    // Do not click the label: that focuses the hidden input of the tab, and some browsers, like
    // Firefox and Safari, scroll the page to it. Instead, check the input and send the change
    // event, on which the theme moves the tab indicator. `data-md-switching` marks the change as
    // not made by the reader, so that the theme does not remember it, and does not adjust the
    // scroll position or click the tabs with the same label, which are handled by this loop.
    label.setAttribute("data-md-switching", "");
    input.checked = true;
    input.dispatchEvent(new Event("change"));
  }
}

// `document$` emits on the first load and after every instant navigation.
if (typeof document$ !== "undefined") {
  document$.subscribe(selectOsTab);
} else {
  document.addEventListener("DOMContentLoaded", selectOsTab);
}
