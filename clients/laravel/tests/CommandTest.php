<?php

namespace Tailhark\Laravel\Tests;

use Illuminate\Support\Facades\Http;

class CommandTest extends TestCase
{
    public function test_it_sends_a_test_event(): void
    {
        Http::fake(['*' => Http::response(['status' => 'accepted'], 202)]);

        $this->artisan('tailhark:test', ['message' => 'hi', '--level' => 'error'])->assertSuccessful();

        Http::assertSent(fn ($request) => $request['events'][0]['message'] === 'hi' && $request['events'][0]['level'] === 'error');
    }

    public function test_it_fails_when_the_key_is_rejected(): void
    {
        Http::fake(['*' => Http::response('', 401)]);

        $this->artisan('tailhark:test')->assertFailed();
    }

    public function test_it_rejects_an_unknown_level(): void
    {
        Http::fake();

        $this->artisan('tailhark:test', ['--level' => 'debug'])->assertFailed();
        Http::assertNothingSent();
    }
}
