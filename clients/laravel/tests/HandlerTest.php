<?php

namespace Tailhark\Laravel\Tests;

use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Log;
use Tailhark\Laravel\Transport;
use RuntimeException;

class HandlerTest extends TestCase
{
    protected function tailhark(): array
    {
        return ['max_events_per_unit' => 5];
    }

    private function flush(): void
    {
        app(Transport::class)->flush();
    }

    public function test_it_sends_a_batch_with_mapped_levels(): void
    {
        Http::fake(['*' => Http::response(['status' => 'accepted'], 202)]);

        Log::channel('tailhark')->notice('hello', ['order_id' => 42]);
        Log::channel('tailhark')->warning('careful');
        Log::channel('tailhark')->emergency('on fire');
        $this->flush();

        Http::assertSentCount(1);
        Http::assertSent(function (Request $request) {
            $events = $request['events'];

            return $request->url() === 'https://tailhark.test/api/ingest/logs'
                && $request->hasHeader('Authorization', 'Bearer thi_testkey')
                && array_column($events, 'level') === ['info', 'warning', 'critical']
                && $events[0]['message'] === 'hello'
                && $events[0]['context']['order_id'] === 42
                && isset($events[0]['occurred_at'])
                && $events[0]['context']['meta']['channel'] === 'tailhark';
        });
    }

    public function test_a_plain_log_call_reaches_tailhark_through_the_default_stack(): void
    {
        Http::fake(['*' => Http::response([], 202)]);

        Log::info('plain call', ['order_id' => 7]);
        report(new RuntimeException('reported'));
        $this->flush();

        Http::assertSent(function (Request $request) {
            $events = $request['events'];

            return count($events) === 2
                && $events[0]['message'] === 'plain call'
                && $events[1]['level'] === 'error'
                && $events[1]['context']['exception']['message'] === 'reported';
        });
    }

    public function test_it_redacts_sensitive_keys_at_any_depth(): void
    {
        Http::fake(['*' => Http::response([], 202)]);

        Log::channel('tailhark')->info('login', ['password' => 'hunter2', 'user' => ['api_key' => 'abc', 'name' => 'Ada']]);
        $this->flush();

        Http::assertSent(function (Request $request) {
            $context = $request['events'][0]['context'];

            return $context['password'] === '[redacted]'
                && $context['user']['api_key'] === '[redacted]'
                && $context['user']['name'] === 'Ada';
        });
    }

    public function test_it_describes_exceptions(): void
    {
        Http::fake(['*' => Http::response([], 202)]);

        Log::channel('tailhark')->error('failed', ['exception' => new RuntimeException('bad thing')]);
        $this->flush();

        Http::assertSent(function (Request $request) {
            $exception = $request['events'][0]['context']['exception'];

            return $exception['class'] === RuntimeException::class && $exception['message'] === 'bad thing';
        });
    }

    public function test_it_never_sends_an_oversized_context_or_an_empty_message(): void
    {
        Http::fake(['*' => Http::response([], 202)]);

        $huge = [];
        foreach (range(1, 200) as $i) {
            $huge["key{$i}"] = str_repeat('x', 900);
        }

        Log::channel('tailhark')->info('', $huge);
        $this->flush();

        Http::assertSent(function (Request $request) {
            $event = $request['events'][0];

            return $event['message'] === '(empty message)'
                && $event['context']['truncated'] === true
                && strlen(json_encode($event['context'])) <= 16000;
        });
    }

    public function test_it_drops_events_beyond_the_limit_and_says_so(): void
    {
        Http::fake(['*' => Http::response([], 202)]);

        foreach (range(1, 8) as $i) {
            Log::channel('tailhark')->info("event {$i}");
        }
        $this->flush();

        Http::assertSent(function (Request $request) {
            $events = $request['events'];

            return count($events) === 6 && str_contains(end($events)['message'], 'dropped 3');
        });
    }

    public function test_a_failing_tailhark_does_not_break_the_app(): void
    {
        Http::fake(['*' => Http::response('nope', 401)]);

        Log::channel('tailhark')->error('still works');
        $this->flush();

        $this->addToAssertionCount(1);
        Http::assertSentCount(1);
    }

    public function test_it_sends_nothing_below_the_configured_level(): void
    {
        config(['logging.channels.tailhark.level' => 'error']);
        app('log')->forgetChannel('tailhark');
        Http::fake();

        Log::channel('tailhark')->info('too quiet');
        $this->flush();

        Http::assertNothingSent();
    }
}
