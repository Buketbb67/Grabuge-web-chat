##
## EPITECH PROJECT, 2026
## Grabuge
## File description:
## Makefile for Rust Backend automation
##

PROJECT_DIR = backend
CARGO       = cargo

.PHONY: all clean fclean re tests_run coverage check

# Default rule: builds the project in release mode for production
all:
	@echo "Building release binary..."
	@cd $(PROJECT_DIR) && $(CARGO) build --release

# Cleans cargo build artifacts
clean:
	@echo "Cleaning cargo artifacts..."
	@cd $(PROJECT_DIR) && $(CARGO) clean

# Cleans artifacts and generated coverage reports
fclean: clean
	@echo "Removing coverage reports..."
	@rm -rf $(PROJECT_DIR)/coverage_report
	@rm -rf $(PROJECT_DIR)/tarpaulin-report.html

# Full rebuild
re: fclean all

# Runs unit tests (Standard Epitech rule)
tests_run:
	@echo "Running unit tests..."
	@cd $(PROJECT_DIR) && $(CARGO) test

# Generates the code coverage report
coverage:
	@echo "Generating coverage report with Tarpaulin..."
	@cd $(PROJECT_DIR) && $(CARGO) tarpaulin --ignore-tests -o Html --output-dir coverage_report
	@echo "Report generated successfully."

# Runs tests and linter (Clippy) without failing on warnings
check: tests_run
	@echo "Running static analysis (Clippy)..."
	@cd $(PROJECT_DIR) && $(CARGO) clippy --no-deps
	@echo "Verification finished."
