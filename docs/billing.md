# Cobros con Stripe

Las suscripciones de los planes de pago ([plans.md](plans.md)) se cobran con **Stripe Checkout**. Stripe aloja la página de pago y el portal del cliente; Tailhark solo crea las sesiones y **cambia el plan cuando Stripe se lo confirma por webhook firmado**. Volver de la página de pago no cambia nada por sí solo: el plan no se puede conseguir visitando una URL.

Sin las variables de abajo la facturación queda apagada: los botones de mejora aparecen desactivados y la app funciona como antes.

## Cómo funciona

1. En **Plan & usage**, el usuario pulsa *Upgrade to Pro*. `POST /billing/checkout/{plan}` crea una sesión de Checkout y lo envía a Stripe.
2. Stripe cobra y llama a `POST /api/webhooks/stripe`. Tailhark verifica la firma (HMAC-SHA256, con tolerancia de 5 minutos contra repeticiones) y actualiza `users.plan`.
3. Al volver, la página se refresca sola durante unos segundos hasta ver el plan nuevo.
4. *Manage subscription* abre el **portal del cliente** de Stripe: cambiar de plan, actualizar la tarjeta, ver facturas o cancelar. Cada cambio llega de vuelta por webhook.

Eventos que se atienden:

| Evento de Stripe | Efecto |
| --- | --- |
| `checkout.session.completed` | Guarda cliente y suscripción y activa el plan comprado |
| `customer.subscription.created` / `updated` | Pone el plan según el precio. `active`, `trialing` y `past_due` mantienen el plan; `canceled`, `unpaid` e `incomplete_expired` vuelven a Free |
| `customer.subscription.deleted` | Vuelve a Free |

Un pago fallido (`past_due`) **no** quita el plan mientras Stripe reintenta; la pantalla avisa al usuario y le ofrece actualizar la tarjeta.

## Configurarlo (modo prueba)

Haz todo esto primero con las claves de **modo de prueba** de Stripe (`sk_test_…`).

1. En el panel de Stripe crea dos productos con un precio **recurrente mensual** cada uno, con el mismo importe que en [`src/plans.rs`](../src/plans.rs): *Pro* ($19) y *Team* ($79). Copia el ID de cada precio (`price_…`).
2. Activa el **portal del cliente** en *Settings → Billing → Customer portal* (permitir cambiar de plan y cancelar).
3. Añade a `.env`:

```ini
STRIPE_SECRET=sk_test_...
STRIPE_PRICE_PRO=price_...
STRIPE_PRICE_TEAM=price_...
STRIPE_WEBHOOK_SECRET=whsec_...
```

4. Para que lleguen los webhooks en local usa la [Stripe CLI](https://docs.stripe.com/stripe-cli). Te da el `whsec_…` de arriba:

```bash
stripe listen --forward-to localhost:8000/api/webhooks/stripe
```

5. Reinicia el servidor, entra en **Plan & usage** y compra con la tarjeta de prueba `4242 4242 4242 4242` (cualquier fecha futura y CVC). Tarjeta que falla: `4000 0000 0000 0341`.

## Pasar a producción

- Crea los productos y precios en **modo real** y usa las claves `sk_live_…` y sus IDs.
- En *Developers → Webhooks* crea un endpoint `https://TU-DOMINIO/api/webhooks/stripe` con los eventos de la tabla de arriba y copia su `whsec_…`.
- `APP_URL` debe ser la URL pública: de ahí salen las direcciones de retorno de Stripe.
- Decide antes de cobrar el **tratamiento fiscal** (IVA y similares) y activa Stripe Tax si lo necesitas. Stripe no es vendedor oficial: los impuestos son responsabilidad de quien vende.

## Qué hay que saber

- Los eventos de Stripe pueden llegar desordenados o repetirse. Aplicarlos es idempotente (fijan el estado actual), pero un evento antiguo que llegara tarde podría pisar a uno nuevo. Stripe reintenta los webhooks fallidos durante días, así que el endpoint responde `200` solo cuando ha procesado.
- Bajar de plan no borra proyectos ni integraciones: solo impide crear más (ver [plans.md](plans.md)).
- No hay periodo de prueba, cupones ni facturación por uso. Se pueden añadir en Stripe sin tocar el código de plan.
- Un usuario con suscripción debe cambiar de plan desde el portal, no comprando otra: el checkout lo rechaza para evitar cobros dobles.

## Código

| Archivo | Qué hace |
| --- | --- |
| `src/billing.rs` | Llamadas a Stripe, verificación de firma y aplicación de eventos |
| `src/http/handlers/billing_checkout.rs` | Crea la sesión de pago |
| `src/http/handlers/billing_portal.rs` | Abre el portal del cliente |
| `src/http/handlers/stripe_webhooks.rs` | Recibe los eventos |
| `tests/billing.rs` | Firma, eventos, checkout y portal (con la API de Stripe simulada) |
