CARGO ?= cargo
TARGET ?=
CARGO_TARGET = $(if $(TARGET),--target $(TARGET),)

.PHONY: run build test lint format packages verify clean

run: build
	./gunterdown

build:
	$(CARGO) build --release $(CARGO_TARGET)

test:
	$(CARGO) test $(CARGO_TARGET)

lint:
	$(CARGO) check $(CARGO_TARGET) --all-targets
	$(CARGO) fmt --all -- --check

format:
	$(CARGO) fmt --all

packages:
	TARGET=$(TARGET) ./scripts/build-packages.sh

verify: lint test build

clean:
	$(CARGO) clean
