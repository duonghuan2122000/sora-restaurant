use laravel::broadcast::Channels;

/// Kênh private/presence và quyền nghe, phục vụ tại POST /broadcasting/auth.
/// Kênh dự kiến (xem docs/yeu-cau-phi-chuc-nang.md): branch.{id}.service, branch.{id}.kitchen, user.{id}.
pub fn routes(_channel: &mut Channels) {}
