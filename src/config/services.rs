use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Stripe, for charging subscriptions. Billing stays off until the secret key and a price are set.
#[derive(Debug, Clone, Section)]
pub struct Stripe {
    /// The account's secret key (`sk_test_…` in test mode).
    #[env("STRIPE_SECRET")]
    pub secret: Option<String>,

    /// Signs the events Stripe sends to `/api/webhooks/stripe` (`whsec_…`).
    #[env("STRIPE_WEBHOOK_SECRET")]
    pub webhook_secret: Option<String>,

    /// The recurring monthly price (`price_…`) of the Pro plan.
    #[env("STRIPE_PRICE_PRO")]
    pub price_pro: Option<String>,

    /// The recurring monthly price (`price_…`) of the Team plan.
    #[env("STRIPE_PRICE_TEAM")]
    pub price_team: Option<String>,
}
