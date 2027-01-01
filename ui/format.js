// Numbers, sizes and dates as shown to the user.
const day = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
const month = new Intl.DateTimeFormat(undefined, { month: "long", year: "numeric", timeZone: "UTC" });
const integer = new Intl.NumberFormat("en-GB");

export const number = n => integer.format(n);
export const plural = (n, one, many) => `${number(n)} ${n === 1 ? one : many}`;

export function size(bytes) {
  if (!bytes) return "";
  if (bytes >= 1e12) return (bytes / 1e12).toFixed(1) + " TB";
  if (bytes >= 1e9) return (bytes / 1e9).toFixed(1) + " GB";
  if (bytes >= 1e6) return Math.round(bytes / 1e6) + " MB";
  return Math.ceil(bytes / 1e3) + " KB";
}

/** "3 files, 4.0 GB", without the size when it is not known. */
export const amount = (n, one, many, bytes) => [plural(n, one, many), size(bytes)].filter(Boolean).join(", ");

/** Rounded down to its first digit: "700 MB", "3 GB", "20 GB". */
export function roughSize(bytes) {
  const step = 10 ** Math.floor(Math.log10(bytes));
  return size(Math.floor(bytes / step) * step).replace(".0", "");
}

export const total = files => files.reduce((sum, { size }) => sum + (size ?? 0), 0);

export const duration = seconds => seconds < 3600 ? `${Math.ceil(seconds / 60)} min` : `${Math.round(seconds / 360) / 10} h`;

export function runtime(minutes) {
  if (!minutes) return "";
  const hours = Math.floor(minutes / 60), rest = Math.round(minutes % 60);
  return [hours && hours + " h", rest && rest + " min"].filter(Boolean).join(" ");
}

export const fileName = path => path.split("/").pop();
export const folderOf = path => path.slice(0, Math.max(0, path.lastIndexOf("/")));

/** When files given up are deleted, from the delay in hours. */
export const afterDelay = hours => hours ? "after " + duration(hours * 3600) : "at the next check";

/** Rounded down to a quarter of an hour. */
export const roughRuntime = minutes => runtime(Math.floor(minutes / 15) * 15) || "Under 15 min";

/** "YYYY-MM-DD…" as a readable day, anything else unchanged. */
export const date = text => written(text, day);
export const monthOf = text => written(text, month);

function written(text, format) {
  const [, y, m, d] = /^(\d{4})-(\d\d)-(\d\d)/.exec(text) ?? [];
  if (!y || m < 1 || m > 12 || d < 1) return text ?? "";
  return format.format(Date.UTC(y, m - 1, d));
}
