use laravel::console::{Console, command};

use crate::actions::space_deletion;

/// Erase the spaces deleted more than 30 days ago, with all their data. Runs every day...
#[command("spaces:erase")]
async fn erase_spaces(console: &mut Console) -> laravel::Result<u8> {
    let erasure = space_deletion::erase_due().await?;

    console.success(format!("Spaces erased: {}.", erasure.erased));
    if erasure.failed > 0 {
        console.error(format!("Spaces that failed: {}. The logs say why.", erasure.failed));
        return Ok(1);
    }

    Ok(0)
}
