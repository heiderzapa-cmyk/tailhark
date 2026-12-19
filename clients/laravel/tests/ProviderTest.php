<?php

namespace Tailhark\Laravel\Tests;

class ProviderTest extends TestCase
{
    public function test_it_adds_the_channel_to_the_default_stack(): void
    {
        $this->assertSame('stack', config('logging.default'));
        $this->assertSame(['single', 'tailhark'], config('logging.channels.stack.channels'));
        $this->assertSame('custom', config('logging.channels.tailhark.driver'));
    }
}
