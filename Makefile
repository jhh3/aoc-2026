SHELL := /bin/bash
DAY ?= 01

help: ## Show this help
	@ grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-8s\033[0m %s\n", $$1, $$2}'

run: ## Run a day on your input: make run DAY=01
	cargo run --quiet --bin $(DAY)

test: ## Run the example tests, all days or one: make test DAY=01
	@ if [[ "$(origin DAY)" == "command line" ]]; then cargo test --bin $(DAY); else cargo test --bins; fi

input: ## Download your puzzle input: make input DAY=01
	scripts/fetch-input.sh $(DAY)

new: ## Start a new day from the template and fetch its input: make new DAY=02
	@ test ! -e src/bin/$(DAY).rs || { echo "src/bin/$(DAY).rs already exists"; exit 1; }
	sed 's/__DAY__/$(shell echo $$((10#$(DAY))))/g' scripts/template.rs > src/bin/$(DAY).rs
	-scripts/fetch-input.sh $(DAY)

.PHONY: help run test input new
