VERSION ?= 0.2.0
HOST_OS   ?= $(shell go env GOOS)
HOST_ARCH ?= $(shell go env GOARCH)
BINARY    ?= terraform-provider-ragnarok
INSTALL_DIR ?= $(HOME)/.terraform.d/plugins/registry.terraform.io/ssahani/ragnarok/$(VERSION)/$(HOST_OS)_$(HOST_ARCH)

.PHONY: build install tidy clean

build:
	go build -o $(BINARY) .

install: build
	mkdir -p $(INSTALL_DIR)
	cp $(BINARY) $(INSTALL_DIR)/$(BINARY)_v$(VERSION)
	@echo "Installed to $(INSTALL_DIR)"

tidy:
	go mod tidy

clean:
	rm -f $(BINARY)
