/*
 * Color the examples of CoCoCheck's text report like the terminal does. The examples stay plain
 * `text` code blocks in the Markdown, so that they read well on GitHub; a block is recognized as a
 * report if it starts with a "Commit N/M" line.
 */

const REPORT_START = /^Commit \d+\/\d+ /;
const DIAGNOSTIC = /^(error|warning)((?:\[[^\]]*\])?)(:.*)$/;
const GUTTER = /^( *)(\d*)( *)(\|)(.*)$/;

function span(className, text) {
  const element = document.createElement("span");
  element.className = className;
  element.textContent = text;
  return element;
}

/* Return the nodes for one line of the report, and the level of the current diagnostic. */
function colorLine(text, level) {
  const diagnostic = DIAGNOSTIC.exec(text);
  if (diagnostic) {
    const [, newLevel, rule, message] = diagnostic;
    return {
      level: newLevel,
      nodes: [span(`cc-${newLevel}`, newLevel + rule), span("cc-message", message)],
    };
  }

  const gutter = GUTTER.exec(text);
  if (gutter && level) {
    const [, indent, number, space, bar, rest] = gutter;
    const nodes = [document.createTextNode(indent)];
    if (number) nodes.push(span("cc-gutter", number));
    nodes.push(document.createTextNode(space), span("cc-gutter", bar));
    // A line without a line number carries the markers that point at the offending text.
    nodes.push(number ? document.createTextNode(rest) : span(`cc-${level}`, rest));
    return { level, nodes };
  }

  return { level: text.trim() === "" ? level : null, nodes: [document.createTextNode(text)] };
}

function colorReport(code) {
  const lines = code.querySelectorAll(":scope > span[id^='__span-']");
  if (lines.length === 0 || !REPORT_START.test(lines[0].textContent)) return;

  let level = null;
  for (const line of lines) {
    // Keep the line anchor that the theme adds, and the trailing newline.
    const anchor = line.querySelector(":scope > a");
    const text = line.textContent.replace(/\n$/, "");
    const result = colorLine(text, level);
    level = result.level;
    line.replaceChildren(...(anchor ? [anchor] : []), ...result.nodes, "\n");
  }
  code.closest(".highlight")?.classList.add("cc-report");
}

function colorReports() {
  for (const code of document.querySelectorAll(".language-text.highlight code:not(.cc-done)")) {
    code.classList.add("cc-done");
    colorReport(code);
  }
}

// `document$` emits on the first load and after every instant navigation.
if (typeof document$ !== "undefined") {
  document$.subscribe(colorReports);
} else {
  document.addEventListener("DOMContentLoaded", colorReports);
}
