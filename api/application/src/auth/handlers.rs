use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};

use super::password;
use crate::{
    error::{AppError, AppResult},
    state::AppState,
    users::repository as users,
};

#[derive(Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
}

/// POST /auth/login { email, password } → { token }
/// Identifiants incorrects → 401, avec le même message et le même temps de
/// réponse que l'email existe ou non.
pub async fn login(State(state): State<AppState>, Json(payload): Json<LoginPayload>) -> AppResult<Json<LoginResponse>> {
    let credentials = users::find_credentials_by_email(&state.db, payload.email.trim()).await?;

    let hash = credentials.as_ref().map(|c| c.password_hash.clone());
    if !password::verify(payload.password, hash).await? {
        return Err(AppError::Unauthorized);
    }
    // verify() ne renvoie true que si l'utilisateur existe
    let user = credentials.ok_or(AppError::Unauthorized)?;

    let token = state.jwt.issue(user.id, user.email, user.roles)?;
    Ok(Json(LoginResponse { token }))
}
