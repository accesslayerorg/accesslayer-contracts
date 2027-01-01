import assert from "node:assert/strict";
import { test } from "node:test";
import { paginateContractQuery } from "../dist/pagination.js";

async function collect(iterable) {
  const items = [];
  for await (const item of iterable) items.push(item);
  return items;
}

test("fetches consecutive pages and stops after a short final page", async () => {
  const calls = [];
  const result = await collect(
    paginateContractQuery(async (offset, limit) => {
      calls.push({ offset, limit });
      return [[1, 2], [3, 4], [5]][offset / 2] ?? [];
    }, { pageSize: 2 }),
  );

  assert.deepEqual(result, [1, 2, 3, 4, 5]);
  assert.deepEqual(calls, [
    { offset: 0, limit: 2 },
    { offset: 2, limit: 2 },
    { offset: 4, limit: 2 },
  ]);
});

test("supports a starting offset and stops at maxItems without over-fetching", async () => {
  const calls = [];
  const result = await collect(
    paginateContractQuery(async (offset, limit) => {
      calls.push({ offset, limit });
      return offset === 10 ? [1, 2, 3] : [4];
    }, { pageSize: 3, startOffset: 10, maxItems: 4 }),
  );

  assert.deepEqual(result, [1, 2, 3, 4]);
  assert.deepEqual(calls, [
    { offset: 10, limit: 3 },
    { offset: 13, limit: 1 },
  ]);
});

test("does not fetch for a zero maxItems limit or an empty result set", async () => {
  let calls = 0;
  assert.deepEqual(
    await collect(paginateContractQuery(async () => {
      calls += 1;
      return [];
    }, { pageSize: 10, maxItems: 0 })),
    [],
  );
  assert.equal(calls, 0);

  assert.deepEqual(
    await collect(paginateContractQuery(async () => {
      calls += 1;
      return [];
    }, { pageSize: 10 })),
    [],
  );
  assert.equal(calls, 1);
});

test("rejects invalid page configuration before fetching", async () => {
  let calls = 0;
  await assert.rejects(
    collect(paginateContractQuery(async () => {
      calls += 1;
      return [];
    }, { pageSize: 0 })),
    RangeError,
  );
  assert.equal(calls, 0);
});

test("propagates fetch failures", async () => {
  const failure = new Error("RPC unavailable");
  await assert.rejects(
    collect(paginateContractQuery(async () => {
      throw failure;
    }, { pageSize: 1 })),
    (error) => error === failure,
  );
});

test("rejects oversized pages and offsets that exceed the contract u32 range", async () => {
  await assert.rejects(
    collect(paginateContractQuery(async () => null, { pageSize: 1 })),
    TypeError,
  );

  await assert.rejects(
    collect(paginateContractQuery(async () => [1, 2], { pageSize: 1 })),
    RangeError,
  );

  let calls = 0;
  await assert.rejects(
    collect(paginateContractQuery(async () => {
      calls += 1;
      return [1];
    }, { pageSize: 1, startOffset: 0xffff_ffff, maxItems: 2 })),
    /offset exceeds the u32 limit/,
  );
  assert.equal(calls, 1);
});
