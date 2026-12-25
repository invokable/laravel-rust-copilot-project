use laravel::ai::{self, Model};
use laravel::console::{Console, command};

/// Send a prompt to GitHub Copilot and print the reply.
///
/// Uses the cheapest model tier by default (COPILOT_MODEL_CHEAPEST,
/// default gpt-6-luna) to keep AI credit usage small. Pass --model to
/// use a specific model ID instead.
#[command("copilot:ask")]
pub async fn copilot_ask(
    /// The prompt to send.
    prompt: String,
    /// Model ID to use instead of the cheapest tier.
    #[arg(long)]
    model: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let pending = ai::prompt(prompt).provider("copilot");

    let pending = match model {
        Some(model) => pending.model(model),
        None => pending.model(Model::Cheapest),
    };

    let response = pending.await?;

    console.line(response.output);

    Ok(())
}
