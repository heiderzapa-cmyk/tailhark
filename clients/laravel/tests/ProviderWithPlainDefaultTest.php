<?php

namespace Tailhark\Laravel\Tests;

class ProviderWithPlainDefaultTest extends TestCase
{
    protected function defaultChannel(): string
    {
        return 'single';
    }

    public function test_it_wraps_a_non_stack_default_channel(): void
    {
        $this->assertSame('tailhark_stack', config('logging.default'));
        $this->assertSame(['single', 'tailhark'], config('logging.channels.tailhark_stack.channels'));
    }
}
