APP := .build/Vault.app
SWIFT := $(wildcard Sources/*/*.swift)
FLAGS := -target arm64-apple-macos15.0 -import-objc-header .build/core.h

.PHONY: build core test run format clean
build: core
	mkdir -p $(APP)/Contents/MacOS
	cp Resources/Info.plist $(APP)/Contents/
	swiftc $(FLAGS) $(SWIFT) .build/libvault.a -o $(APP)/Contents/MacOS/Vault
	codesign --force --sign - $(APP)
	codesign --verify --strict $(APP)

core:
	mkdir -p .build
	blood build vault --emit staticlib --emit-header .build/core.h -o .build/libvault.a

test: core
	blood test
	blood check
	blood lint
	swiftc $(FLAGS) Sources/Models/*.swift Sources/Bitwarden/*.swift Sources/App/Vault.swift Tests/*.swift .build/libvault.a -o .build/tests
	.build/tests

run: build
	open $(APP)

format:
	xcrun swift-format format --in-place --recursive Sources Tests

clean:
	rm -rf .build
