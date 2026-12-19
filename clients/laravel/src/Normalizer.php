<?php

namespace Tailhark\Laravel;

use BackedEnum;
use DateTimeInterface;
use JsonSerializable;
use Stringable;
use Throwable;
use UnitEnum;

/**
 * Turns whatever developers put in a log context into plain JSON-safe data that fits Tailhark's limits.
 * One bad value (a closure, a resource, invalid UTF-8) must never make a whole batch fail.
 */
final class Normalizer
{
    private const MAX_DEPTH = 6;

    private const MAX_STRING = 1000;

    private const MAX_ITEMS = 50;

    public const MAX_MESSAGE = 4096;

    public const MAX_CONTEXT_BYTES = 16000;

    /** @param list<string> $redact */
    public function __construct(private readonly array $redact = [])
    {
    }

    public function message(string $message): string
    {
        $message = mb_scrub($message);

        return $message === '' ? '(empty message)' : mb_substr($message, 0, self::MAX_MESSAGE);
    }

    /**
     * @param  array<array-key, mixed>  $context
     * @return array<array-key, mixed>
     */
    public function context(array $context): array
    {
        return $this->items($context, 0);
    }

    /**
     * Keeps the context under Tailhark's 16 KB limit, replacing it with a marker when it is too big.
     *
     * @param  array<array-key, mixed>  $context
     * @return array<array-key, mixed>
     */
    public function fit(array $context): array
    {
        $json = json_encode($context, JSON_PARTIAL_OUTPUT_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE);

        if ($json !== false && strlen($json) <= self::MAX_CONTEXT_BYTES) {
            return $context;
        }

        return array_filter([
            'truncated' => true,
            'keys' => array_slice(array_map('strval', array_keys($context)), 0, 20),
            'meta' => $context['meta'] ?? null,
        ], fn ($value) => $value !== null);
    }

    /**
     * @param  array<array-key, mixed>  $data
     * @return array<array-key, mixed>
     */
    private function items(array $data, int $depth): array
    {
        $out = [];
        $count = 0;

        foreach ($data as $key => $value) {
            if (++$count > self::MAX_ITEMS) {
                $out['…'] = (count($data) - self::MAX_ITEMS).' more items';
                break;
            }

            $out[$key] = $this->isSensitive((string) $key) ? '[redacted]' : $this->value($value, $depth + 1);
        }

        return $out;
    }

    private function value(mixed $value, int $depth): mixed
    {
        return match (true) {
            $value === null, is_bool($value), is_int($value) => $value,
            is_float($value) => is_finite($value) ? $value : (string) $value,
            is_string($value) => $this->string($value),
            $value instanceof Throwable => $this->exception($value),
            $value instanceof DateTimeInterface => $value->format(DATE_ATOM),
            $value instanceof BackedEnum => $value->value,
            $value instanceof UnitEnum => $value->name,
            is_array($value) => $depth >= self::MAX_DEPTH ? '[max depth]' : $this->items($value, $depth),
            $value instanceof JsonSerializable => $depth >= self::MAX_DEPTH ? '['.$value::class.']' : $this->serializable($value, $depth),
            $value instanceof Stringable => $this->string((string) $value),
            is_object($value) => '['.$value::class.']',
            is_resource($value) => '[resource]',
            default => '[unserializable]',
        };
    }

    private function serializable(JsonSerializable $value, int $depth): mixed
    {
        try {
            return $this->value($value->jsonSerialize(), $depth);
        } catch (Throwable) {
            return '['.$value::class.']';
        }
    }

    private function string(string $value): string
    {
        $value = mb_scrub($value);

        return mb_strlen($value) > self::MAX_STRING ? mb_substr($value, 0, self::MAX_STRING).'…' : $value;
    }

    /** @return array<string, mixed> */
    private function exception(Throwable $e): array
    {
        $data = [
            'class' => $e::class,
            'message' => $this->string($e->getMessage()),
            'code' => $e->getCode(),
            'file' => $e->getFile().':'.$e->getLine(),
            'trace' => array_slice(explode("\n", $e->getTraceAsString()), 0, 10),
        ];

        if ($e->getPrevious() !== null) {
            $data['previous'] = $e->getPrevious()::class.': '.$this->string($e->getPrevious()->getMessage());
        }

        return $data;
    }

    private function isSensitive(string $key): bool
    {
        $key = strtolower($key);

        foreach ($this->redact as $needle) {
            if ($needle !== '' && str_contains($key, strtolower($needle))) {
                return true;
            }
        }

        return false;
    }
}
