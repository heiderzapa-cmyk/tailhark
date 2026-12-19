<?php

namespace Tailhark\Laravel\Tests;

class ProviderWithoutAutoStackTest extends TestCase
{
    protected function tailhark(): array
    {
        return ['auto_stack' => false];
    }

    public function test_it_only_defines_the_channel(): void
    {
        $this->assertSame(['single'], config('logging.channels.stack.channels'));
        $this->assertNotNull(config('logging.channels.tailhark'));
    }
}
