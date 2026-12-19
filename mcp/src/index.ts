#!/usr/bin/env node
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';

import { TailharkClient } from './client.js';
import { createServer } from './server.js';

const url = process.env.TAILHARK_URL;
const token = process.env.TAILHARK_TOKEN;

if (!url || !token) {
    // stdout belongs to the protocol, so anything for a human goes to stderr.
    console.error('Tailhark MCP: set TAILHARK_URL and TAILHARK_TOKEN (create a token under "API tokens" in Tailhark).');
    process.exit(1);
}

await createServer(new TailharkClient(url, token)).connect(new StdioServerTransport());
