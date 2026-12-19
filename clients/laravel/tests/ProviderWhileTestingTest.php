<?php

namespace Tailhark\Laravel\Tests;

class ProviderWhileTestingTest extends TestCase
{
    protected function tailhark(): array
    {
        return ['enable_in_tests' => false];
    }

    public function test_it_stays_quiet_while_the_host_app_runs_its_tests(): void
    {
        $this->assertNull(config('logging.channels.tailhark'));
    }
}
