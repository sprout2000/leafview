// Builds the app with a build number made of the date and a counter,
// e.g. 20270102.1, then 20270102.2 for the next build on the same day.

import { readFileSync, writeFileSync } from "node:fs";
import { logError, run } from "@tauri-apps/cli";

// The last number used on this computer. Not committed.
const FILE = new URL("../.build-number", import.meta.url);

const lastNumber = () => {
  try {
    return readFileSync(FILE, "utf8").trim();
  } catch (err) {
    if (err.code === "ENOENT") return "";
    throw err;
  }
};

const nextNumber = () => {
  const now = new Date();
  const today = [
    now.getFullYear(),
    String(now.getMonth() + 1).padStart(2, "0"),
    String(now.getDate()).padStart(2, "0"),
  ].join("");
  const [date, count] = lastNumber().split(".");

  return `${today}.${date === today ? Number(count) + 1 : 1}`;
};

const buildNumber = nextNumber();
// Written before the build, so that a failed build never shares its number.
writeFileSync(FILE, `${buildNumber}\n`);
console.log(`Build number: ${buildNumber}`);

// Shown in the about dialog of Windows and Linux (see actions.rs).
process.env.LEAFVIEW_BUILD_NUMBER = buildNumber;

const config = { bundle: { macOS: { bundleVersion: buildNumber } } };

try {
  await run(
    ["build", "--config", JSON.stringify(config), ...process.argv.slice(2)],
    "tauri",
  );
} catch (err) {
  logError(err.message);
  process.exit(1);
}
