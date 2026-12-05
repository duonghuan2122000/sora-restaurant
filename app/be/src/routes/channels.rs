use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

/// Kênh private/presence và quyền nghe, phục vụ tại POST /broadcasting/auth.
/// Kênh dự kiến (xem docs/yeu-cau-phi-chuc-nang.md): branch.{id}.service, branch.{id}.kitchen, user.{id}.
pub fn routes(channel: &mut Channels) {
    // Kênh thử N-05 (tạm, gỡ trước production): `Authenticated<User>` tự trả 403 cho khách.
    channel.private("spike.private", spike_private);
    channel.private("spike.denied", spike_denied);
}

async fn spike_private(_user: Authenticated<User>) -> bool {
    true
}

async fn spike_denied(_user: Authenticated<User>) -> bool {
    false
}
