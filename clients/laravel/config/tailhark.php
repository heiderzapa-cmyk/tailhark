<?php

return [

    /*
    | Where to send the logs. Setting TAILHARK_URL and TAILHARK_KEY is all you need:
    | the package then adds itself to your default log channel.
    */

    'url' => env('TAILHARK_URL'),

    'key' => env('TAILHARK_KEY'),

    // Set to false to stop sending without removing the credentials.
    'enabled' => env('TAILHARK_ENABLED', true),

    // Minimum Monolog level to send: debug, info, notice, warning, error, critical, alert, emergency.
    'level' => env('TAILHARK_LEVEL', 'info'),

    /*
    | Add the "tailhark" channel to your default log channel automatically. Turn it off if you
    | prefer to list "tailhark" yourself in config/logging.php.
    */

    'auto_stack' => env('TAILHARK_AUTO_STACK', true),

    // Seconds to wait for Tailhark before giving up. A slow monitor must never slow the app down.
    'timeout' => (float) env('TAILHARK_TIMEOUT', 2),

    // Events per HTTP request (Tailhark accepts up to 500).
    'batch_size' => 100,

    // Safety valve against log loops: events beyond this per request / job / command are dropped.
    'max_events_per_unit' => 500,

    /*
    | Send from a queue instead of at the end of the request. Needs a queue worker in your app.
    */

    'queue' => [
        'enabled' => env('TAILHARK_QUEUE', false),
        'connection' => env('TAILHARK_QUEUE_CONNECTION'),
        'name' => env('TAILHARK_QUEUE_NAME'),
    ],

    // Free text (a git SHA, a version) added to every event so you can tell deployments apart.
    'release' => env('TAILHARK_RELEASE'),

    // Context keys containing any of these words are replaced with [redacted] before sending.
    'redact' => [
        'password', 'passwd', 'secret', 'token', 'authorization', 'api_key', 'apikey',
        'cookie', 'session', 'credit_card', 'card_number', 'cvv', 'ssn',
    ],

    // Only for this package's own tests: capture logs while running PHPUnit.
    'enable_in_tests' => false,

];
