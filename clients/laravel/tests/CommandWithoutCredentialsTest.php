<?php

namespace Tailhark\Laravel\Tests;

use Illuminate\Support\Facades\Http;

class CommandWithoutCredentialsTest extends TestCase
{
    protected function tailhark(): array
    {
        return ['key' => null];
    }

    public function test_it_explains_what_is_missing(): void
    {
        Http::fake();

        $this->artisan('tailhark:test')->assertFailed();
        Http::assertNothingSent();
    }
}
