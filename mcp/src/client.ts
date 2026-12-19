export type Fetch = typeof fetch;

export class TailharkError extends Error {
    constructor(
        message: string,
        readonly status: number,
    ) {
        super(message);
    }
}

type Query = Record<string, string | number | undefined>;

/** A small client for the read API (`/api/v1`). */
export class TailharkClient {
    private readonly base: string;

    constructor(
        baseUrl: string,
        private readonly token: string,
        private readonly doFetch: Fetch = fetch,
    ) {
        this.base = baseUrl.replace(/\/+$/, '');
    }

    async get<T>(path: string, query: Query = {}): Promise<T> {
        const url = new URL(`${this.base}/api/v1/${path}`);
        for (const [key, value] of Object.entries(query)) {
            if (value !== undefined && value !== '') url.searchParams.set(key, String(value));
        }

        let response: Response;
        try {
            response = await this.doFetch(url, {
                headers: { Authorization: `Bearer ${this.token}`, Accept: 'application/json' },
                signal: AbortSignal.timeout(15_000),
            });
        } catch (error) {
            throw new TailharkError(
                `Could not reach Tailhark at ${this.base}: ${error instanceof Error ? error.message : String(error)}`,
                0,
            );
        }

        const body = (await response.json().catch(() => ({}))) as { message?: string };
        if (!response.ok) {
            const message = (body.message ?? `Request failed with ${response.status}`).replace(/[.\s]+$/, '');
            const hint =
                response.status === 401 ? ' Check TAILHARK_TOKEN: create one in Tailhark under API tokens.' : '';
            throw new TailharkError(`${message}.${hint}`, response.status);
        }

        return body as T;
    }
}
