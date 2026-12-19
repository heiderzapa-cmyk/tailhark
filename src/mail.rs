use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "[Tailhark] {rule} fired on {project}")]
pub struct AlertFiredMail {
    pub rule: String,
    pub project: String,
    pub level: String,
    pub count: i64,
    pub window_minutes: i64,
    pub url: String,
}
