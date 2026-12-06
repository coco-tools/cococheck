/*
 * Select the tab of the reader's operating system in tabs labeled "Linux", "macOS", and "Windows",
 * like the installation commands. A tab the reader selected before takes precedence: the theme
 * remembers it and selects it in all tabs with the same label.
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
    if (label.textContent.trim() === os) {
      // Clicking the label lets the theme move the tab indicator and select the same tab in the
      // other tab sets on the page.
      label.click();
      return;
    }
  }
}

// `document$` emits on the first load and after every instant navigation.
if (typeof document$ !== "undefined") {
  document$.subscribe(selectOsTab);
} else {
  document.addEventListener("DOMContentLoaded", selectOsTab);
}
