APP_ID := io.github.fallacyclassroom.FallacyClassroom
PREFIX ?= /usr/local

.PHONY: build test run install flatpak flatpak-bundle clean

build:
	cargo build --release

test:
	cargo test

run:
	cargo run

install: build
	install -Dm755 target/release/fallacy-classroom $(DESTDIR)$(PREFIX)/bin/fallacy-classroom
	install -Dm644 data/$(APP_ID).desktop $(DESTDIR)$(PREFIX)/share/applications/$(APP_ID).desktop
	install -Dm644 data/$(APP_ID).metainfo.xml $(DESTDIR)$(PREFIX)/share/metainfo/$(APP_ID).metainfo.xml
	install -Dm644 data/icons/hicolor/scalable/apps/$(APP_ID).svg $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(APP_ID).svg

flatpak:
	./flatpak/build-flatpak.sh

flatpak-bundle:
	./flatpak/build-flatpak.sh --bundle

clean:
	cargo clean
	rm -rf flatpak-build flatpak-repo vendor .cargo fallacy-classroom.flatpak
