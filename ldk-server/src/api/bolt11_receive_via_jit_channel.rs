// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use std::sync::Arc;

use hex::FromHex;
use ldk_node::lightning_types::payment::PaymentHash;
use ldk_server_grpc::api::{
	Bolt11ReceiveVariableAmountViaJitChannelForHashRequest,
	Bolt11ReceiveVariableAmountViaJitChannelForHashResponse,
	Bolt11ReceiveVariableAmountViaJitChannelRequest,
	Bolt11ReceiveVariableAmountViaJitChannelResponse, Bolt11ReceiveViaJitChannelForHashRequest,
	Bolt11ReceiveViaJitChannelForHashResponse, Bolt11ReceiveViaJitChannelRequest,
	Bolt11ReceiveViaJitChannelResponse,
};

use crate::api::error::LdkServerError;
use crate::api::error::LdkServerErrorCode::InvalidRequestError;
use crate::service::Context;
use crate::util::proto_adapter::proto_to_bolt11_description;

pub(crate) async fn handle_bolt11_receive_via_jit_channel_request(
	context: Arc<Context>, request: Bolt11ReceiveViaJitChannelRequest,
) -> Result<Bolt11ReceiveViaJitChannelResponse, LdkServerError> {
	refuse_fee_limit(TOTAL_FEE_LIMIT, request.max_total_lsp_fee_limit_msat)?;
	let description = proto_to_bolt11_description(request.description)?;
	let invoice = context.node.bolt11_payment().receive_via_jit_channel(
		request.amount_msat,
		&description,
		request.expiry_secs,
	)?;

	Ok(Bolt11ReceiveViaJitChannelResponse { invoice: invoice.to_string() })
}

pub(crate) async fn handle_bolt11_receive_variable_amount_via_jit_channel_request(
	context: Arc<Context>, request: Bolt11ReceiveVariableAmountViaJitChannelRequest,
) -> Result<Bolt11ReceiveVariableAmountViaJitChannelResponse, LdkServerError> {
	refuse_fee_limit(PROPORTIONAL_FEE_LIMIT, request.max_proportional_lsp_fee_limit_ppm_msat)?;
	let description = proto_to_bolt11_description(request.description)?;
	let invoice = context
		.node
		.bolt11_payment()
		.receive_variable_amount_via_jit_channel(&description, request.expiry_secs)?;

	Ok(Bolt11ReceiveVariableAmountViaJitChannelResponse { invoice: invoice.to_string() })
}

pub(crate) async fn handle_bolt11_receive_via_jit_channel_for_hash_request(
	context: Arc<Context>, request: Bolt11ReceiveViaJitChannelForHashRequest,
) -> Result<Bolt11ReceiveViaJitChannelForHashResponse, LdkServerError> {
	refuse_fee_limit(TOTAL_FEE_LIMIT, request.max_total_lsp_fee_limit_msat)?;
	let description = proto_to_bolt11_description(request.description)?;
	let hash_bytes = <[u8; 32]>::from_hex(&request.payment_hash).map_err(|_| {
		LdkServerError::new(
			InvalidRequestError,
			"Invalid payment_hash, must be a 32-byte hex string.".to_string(),
		)
	})?;
	let payment_hash = PaymentHash(hash_bytes);
	let invoice = context.node.bolt11_payment().receive_via_jit_channel_for_hash(
		request.amount_msat,
		&description,
		request.expiry_secs,
		payment_hash,
	)?;

	Ok(Bolt11ReceiveViaJitChannelForHashResponse { invoice: invoice.to_string() })
}

pub(crate) async fn handle_bolt11_receive_variable_amount_via_jit_channel_for_hash_request(
	context: Arc<Context>, request: Bolt11ReceiveVariableAmountViaJitChannelForHashRequest,
) -> Result<Bolt11ReceiveVariableAmountViaJitChannelForHashResponse, LdkServerError> {
	refuse_fee_limit(PROPORTIONAL_FEE_LIMIT, request.max_proportional_lsp_fee_limit_ppm_msat)?;
	let description = proto_to_bolt11_description(request.description)?;
	let hash_bytes = <[u8; 32]>::from_hex(&request.payment_hash).map_err(|_| {
		LdkServerError::new(
			InvalidRequestError,
			"Invalid payment_hash, must be a 32-byte hex string.".to_string(),
		)
	})?;
	let payment_hash = PaymentHash(hash_bytes);
	let invoice = context.node.bolt11_payment().receive_variable_amount_via_jit_channel_for_hash(
		&description,
		request.expiry_secs,
		payment_hash,
	)?;
	Ok(Bolt11ReceiveVariableAmountViaJitChannelForHashResponse { invoice: invoice.to_string() })
}

/// A per-request LSPS2 fee limit LDK Node no longer accepts, and what applies instead.
struct FeeLimitField {
	name: &'static str,
	instead: &'static str,
}

const TOTAL_FEE_LIMIT: FeeLimitField = FeeLimitField {
	name: "max_total_lsp_fee_limit_msat",
	instead: "set `liquidity.lsps2_max_total_lsp_fee_limit_msat` in the config instead",
};

const PROPORTIONAL_FEE_LIMIT: FeeLimitField = FeeLimitField {
	name: "max_proportional_lsp_fee_limit_ppm_msat",
	instead: "the proportional fee negotiated with the LSP applies, capped by \
	          `liquidity.lsps2_max_total_lsp_fee_limit_msat` in the config if set",
};

/// LDK Node takes the LSPS2 fee limit from its config, so a per-request limit would go unenforced.
fn refuse_fee_limit(field: FeeLimitField, limit: Option<u64>) -> Result<(), LdkServerError> {
	match limit {
		None => Ok(()),
		Some(_) => Err(LdkServerError::new(
			InvalidRequestError,
			format!("`{}` is no longer supported; {}.", field.name, field.instead),
		)),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::api::error::LdkServerErrorCode;

	#[test]
	fn per_request_fee_limit_is_refused() {
		assert!(refuse_fee_limit(TOTAL_FEE_LIMIT, None).is_ok());
		let error = refuse_fee_limit(TOTAL_FEE_LIMIT, Some(1_000)).unwrap_err();
		assert_eq!(error.error_code, LdkServerErrorCode::InvalidRequestError);
		assert!(error.message.contains("`max_total_lsp_fee_limit_msat` is no longer supported"));
	}
}
