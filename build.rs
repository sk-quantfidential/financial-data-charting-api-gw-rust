fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configure tonic-build for gRPC code generation
    tonic_build::configure()
        .build_server(true)
        .build_client(false)
        .out_dir("src/infrastructure/external")
        .compile_protos(
            &[
                "../protobuf-schemas/api/v1/market_data_service.proto",
                "../protobuf-schemas/api/v1/instrument_service.proto",
                "../protobuf-schemas/api/v1/analytics_service.proto",
            ],
            &["../protobuf-schemas"],
        )?;

    Ok(())
}