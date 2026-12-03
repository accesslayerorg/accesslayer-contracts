import assert from "node:assert/strict";
import { test } from "node:test";
import { sanitizeBindings } from "./postprocess-bindings.mjs";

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
