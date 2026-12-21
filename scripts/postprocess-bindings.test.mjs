import assert from "node:assert/strict";
import { test } from "node:test";
import { resolveErrorExports, sanitizeBindings } from "./postprocess-bindings.mjs";

test("keeps contract options distinct from SDK method options", () => {
  const source = `export interface Client {
  create_poll: ({question, options}: {question: string, options: Array<string>}, options?: MethodOptions) => Promise<void>
  get_poll: ({id}: {id: number}, options?: MethodOptions) => Promise<void>
}`;
  assert.equal(sanitizeBindings(source, []), source.replace("({question, options}:", "(args:"));
});

test("keeps duplicate unreferenced interfaces separate without changing the embedded spec", () => {
  const source = `export interface VolumeBucket {
  bucket_start: u32;
}
export interface VolumeBucket {
  bucket_start: u64;
}
const spec = new ContractSpec(["YWJj"]);`;
  const expected = source.replace("VolumeBucket {\n  bucket_start: u64", "VolumeBucket_2 {\n  bucket_start: u64");
  assert.equal(sanitizeBindings(source, []), expected);

  const spec = [{ function_v0: { outputs: [{ vec: { element_type: { udt: { name: "VolumeBucket" } } } }] } }];
  assert.throws(() => sanitizeBindings(source, spec), /duplicate interface VolumeBucket referenced/);
});

test("keeps colliding contract and guard error codes in separate tables", () => {
  const source = 'export const Errors = { 1: {message:"Unauthorized"} }\nexport const Errors = { 1: {message:"Reentrant"} }';
  const spec = Array.from({ length: 2 }, () => ({ udt_error_enum_v0: { name: "Error" } }));
  assert.equal(sanitizeBindings(source, spec), source.replace('Errors = { 1: {message:"Reentrant"}', 'Errors_2 = { 1: {message:"Reentrant"}'));
  assert.deepEqual(resolveErrorExports(spec, source, "contract"), [
    { name: "Error", exportedName: "Errors" },
    { name: "Error_2", exportedName: "Errors_2" },
  ]);
});

test("emits the hidden vesting DataKey type and strips generated trailing spaces", () => {
  const source = [
    "export interface Client {",
    "  bump: ({keys}: {keys: Array<DataKey>}) => Promise<u32>",
    "  /**",
    "   * ",
    "   */",
    "}",
  ].join("\n");
  const result = sanitizeBindings(source, [], "vesting-contract");
  assert.match(result, /export type DataKey =/);
  assert.ok(result.includes('tag: "Vest"; values: readonly [u64]'));
  assert.doesNotMatch(result, /[ \t]+$/m);
});

test("reserves existing names before assigning suffixes", () => {
  const source = ["Error", "Error", "Error_2"].map((name) => `export const ${name} = {}`).join("\n");
  const spec = ["Error", "Error", "Error_2"].map((name) => ({ udt_error_enum_v0: { name } }));
  assert.equal(sanitizeBindings(source, spec), "export const Error = {}\nexport const Error_3 = {}\nexport const Error_2 = {}");
  assert.deepEqual(resolveErrorExports(spec, source, "contract").map(({ exportedName }) => exportedName), ["Error", "Error_2", "Error_3"]);
  assert.throws(() => resolveErrorExports(spec, "", "contract"), /no client export/);
});
