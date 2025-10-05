use auth_service::auth_service_server::{AuthService, AuthServiceServer};

pub mod auth_service {
    tonic::include_proto!("auth");
}

pub struct AuthService {}

impl AuthService for AuthService {
    async fn sign_in(
        &self,
        request: tonic::Request<auth_service::signInReq>,
    ) -> tonic::Response<auth_service::signInResp> {
        todo!()
    }
}
fn main() {}
