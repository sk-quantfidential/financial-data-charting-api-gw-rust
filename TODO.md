# Charting API Gateway (Rust) TODO List

## Current Epic: epic-FDP-0001-financial-data-mvp
**Goal**: Build Rust-based REST API gateway serving financial data
**Target**: September 15, 2025
**Status**: Not Started (0/6 behaviors complete)

### Completed ✅
(No completed tasks yet)

### In Progress 🚧
(No tasks in progress yet)

### Ready to Start 📋
- [ ] `feature/epic-FDP-0001-scaffold-rust-axum` - Scaffold Rust project using axum
  - Behavior: As a developer, I want a working Rust web server so that I can build API endpoints
  - Test: test_should_start_server_and_respond_to_health_check
  - Estimate: 1 day
  - Dependencies: Basic ProtoBuf schemas for reference

- [ ] `feature/epic-FDP-0001-define-rust-data-structures` - Define initial data structures (candle, L1/L2)
  - Behavior: As an API, I want typed data structures so that I can handle financial data safely
  - Test: test_should_serialize_deserialize_market_data_structures
  - Estimate: 1 day
  - Dependencies: Scaffold complete, ProtoBuf schemas defined

- [ ] `feature/epic-FDP-0001-load-local-financial-data` - Load pre-generated financial data from local files
  - Behavior: As an API, I want to read test data from files so that I can serve realistic responses
  - Test: test_should_load_sample_candle_data_from_json
  - Estimate: 2 days
  - Dependencies: Data structures defined

- [ ] `feature/epic-FDP-0001-implement-rest-endpoints` - Implement REST endpoints to serve charting data
  - Behavior: As a frontend, I want REST endpoints so that I can fetch financial data
  - Test: test_should_return_candle_data_via_get_endpoint
  - Estimate: 2 days
  - Dependencies: Data loading complete

- [ ] `feature/epic-FDP-0001-add-error-handling-logging` - Add basic error handling and logging
  - Behavior: As a developer, I want proper error handling so that I can debug issues
  - Test: test_should_log_errors_and_return_proper_http_status
  - Estimate: 1 day
  - Dependencies: REST endpoints implemented

- [ ] `feature/epic-FDP-0001-dockerize-api-service` - Dockerize the service
  - Behavior: As a DevOps engineer, I want a containerized service so that I can deploy consistently
  - Test: test_should_build_and_run_docker_container
  - Estimate: 0.5 days
  - Dependencies: Error handling complete

### Blocked 🔴
(No blocked tasks yet)

### Planned 📋 (Future Epics)
- [ ] `feature/epic-FDP-0003-setup-timescaledb` - Set up TimescaleDB instance
- [ ] `feature/epic-FDP-0003-define-db-schema` - Define schema for candle, L1/L2, and metadata
- [ ] `feature/epic-FDP-0003-connect-rust-timescaledb` - Connect Rust API to TimescaleDB using sqlx
- [ ] `feature/epic-FDP-0003-implement-data-ingestion` - Implement data ingestion and query logic
- [ ] `feature/epic-FDP-0003-migrate-test-data` - Migrate pre-generated data into TimescaleDB
- [ ] `feature/epic-FDP-0003-add-db-health-check` - Add health check endpoint for DB connectivity

## Next Epic: epic-FDP-0003-persistence-integration
**Goal**: Add TimescaleDB persistence capabilities
**Target**: Q4 2025
**Status**: Planning

### Technical Requirements
- Use axum web framework for REST API
- Implement proper Rust error handling with Result types
- Use serde for JSON serialization/deserialization
- Follow Clean Architecture principles (domain, application, infrastructure layers)
- All financial data must use appropriate decimal types (rust_decimal crate)
- Include both event_time and ingestion_time for all market data
- Validate financial instrument identifiers (ISIN, CUSIP) before processing

## Bugs 🐛
(No bugs reported yet)

## Technical Debt 💳

### Code Quality
- [ ] Define error handling patterns and custom error types
- [ ] Establish logging standards (structured logging with tracing)
- [ ] Create request/response validation patterns
- [ ] Define API documentation strategy (OpenAPI/Swagger)

### Architecture
- [ ] Establish repository pattern for data access
- [ ] Define service layer abstractions
- [ ] Create configuration management strategy
- [ ] Plan for dependency injection patterns

### Testing
- [ ] Set up integration test framework
- [ ] Create test data fixtures and builders
- [ ] Define API contract testing approach
- [ ] Add performance/load testing framework

## Documentation Needs 📚

### API Documentation
- [ ] `document/api-endpoints` - REST API endpoint documentation
- [ ] `document/data-models` - Financial data structure documentation
- [ ] `document/error-codes` - API error codes and meanings

### Development Docs
- [ ] `document/local-development` - Local development setup guide
- [ ] `document/rust-architecture` - Code organization and patterns
- [ ] `document/testing-approach` - Testing strategy and examples

## Notes & Decisions 📝

### Key Technical Decisions Needed
- Database ORM choice: sqlx (async, compile-time checked) vs diesel (mature, synchronous)
- Decimal precision library: rust_decimal vs bigdecimal
- Async runtime: tokio (default with axum) vs async-std
- JSON/serialization: serde_json vs simd-json for performance

### Financial Domain Requirements
- All monetary values must use decimal types, never floats
- Market data timestamps must be timezone-aware (chrono with UTC)
- Financial instrument IDs must be validated against checksums
- Rate limiting required for external market data sources
- Audit trail required for all data mutations

## Metrics & Progress 📊

### epic-FDP-0001 Progress
- Started: TBD
- Expected: September 15, 2025
- Behaviors: 0/6 complete (0%)
- Velocity: TBD

### Dependencies
- **External**: ProtoBuf schemas must be defined first
- **Internal**: None (this component can start independently with basic schemas)
- **Blocking**: Frontend development (API endpoints needed for frontend to consume)

## Review Schedule 📅

- **Weekly**: Update task progress (Fridays)
- **Bi-weekly**: Review technical decisions and architecture patterns
- **Per Epic**: Retrospective on Rust-specific learnings and patterns