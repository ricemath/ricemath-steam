import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function fields(path: string | URL): string[][] {
  return readFileSync(path, "utf8")
    .split("\n")
    .filter((s) => s && !s.startsWith("#"))
    .map((s) => s.split("\t"));
}
export function numberOf(hex: string): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function list(value: string): string[] {
  return value === "-" ? [] : value.split(",");
}
export function results(path: string): string[][] {
  const rows = fields(path);
  const end = rows.pop();
  assert.equal(end?.[0], `END ${String(rows.length)}`);
  for (const row of rows) {
    assert.equal(row.length, 8);
    assert.equal(row[0], "R");
    assert.ok(row[1] === "f64" || row[1] === "f32");
  }
  return rows.filter((row) => row[1] === "f64");
}
