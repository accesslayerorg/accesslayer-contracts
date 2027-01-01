export type ContractQueryPageFetcher<T> = (
  offset: number,
  limit: number,
) => Promise<readonly T[]>;

export interface ContractQueryPaginationOptions {
  /** Maximum number of records requested per page. */
  pageSize: number;
  /** Record offset for the first page. Defaults to 0. */
  startOffset?: number;
  /** Maximum number of records to yield. Defaults to no limit. */
  maxItems?: number;
}

const MAX_U32 = 0xffff_ffff;

function validateInteger(name: string, value: number, minimum: number, maximum: number): void {
  if (!Number.isSafeInteger(value) || value < minimum || value > maximum) {
    throw new RangeError(`${name} must be a safe integer between ${minimum} and ${maximum}`);
  }
}

/**
 * Iterates over records returned by an offset/limit contract query.
 * An empty or short page marks the end of the result set; fetch errors are
 * propagated to the caller.
 */
export async function* paginateContractQuery<T>(
  fetchPage: ContractQueryPageFetcher<T>,
  options: ContractQueryPaginationOptions,
): AsyncGenerator<T, void, undefined> {
  if (typeof fetchPage !== "function") {
    throw new TypeError("fetchPage must be a function");
  }
  if (!options || typeof options !== "object") {
    throw new TypeError("pagination options are required");
  }

  const { pageSize, startOffset = 0, maxItems } = options;
  validateInteger("pageSize", pageSize, 1, MAX_U32);
  validateInteger("startOffset", startOffset, 0, MAX_U32);
  if (maxItems !== undefined) {
    validateInteger("maxItems", maxItems, 0, Number.MAX_SAFE_INTEGER);
  }

  const itemLimit = maxItems ?? Number.POSITIVE_INFINITY;
  let offset = startOffset;
  let yielded = 0;

  while (yielded < itemLimit) {
    if (offset > MAX_U32) {
      throw new RangeError("next contract query offset exceeds the u32 limit");
    }

    const limit = Math.min(pageSize, itemLimit - yielded);
    const page = await fetchPage(offset, limit);
    if (!Array.isArray(page)) {
      throw new TypeError("fetchPage must return an array");
    }
    if (page.length > limit) {
      throw new RangeError(`fetchPage returned ${page.length} items for a limit of ${limit}`);
    }

    for (const item of page) {
      yield item;
      yielded += 1;
    }

    if (page.length < limit) {
      return;
    }
    offset += page.length;
  }
}
