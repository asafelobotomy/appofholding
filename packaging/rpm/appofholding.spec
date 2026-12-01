# A DRAFT spec: package names follow Fedora conventions but have not been checked on Fedora.
# Build from a prepared source tree with:  rpmbuild -bb --build-in-place packaging/rpm/appofholding.spec
Name:           appofholding
Version:        0.12.7
Release:        1%{?dist}
Summary:        AppImage manager with updates, launch options and sandboxing
License:        GPL-3.0-or-later
URL:            https://github.com/asafelobotomy/appofholding

BuildRequires:  cargo
BuildRequires:  gcc-c++
BuildRequires:  cmake
BuildRequires:  qt6-qtbase-devel
BuildRequires:  qt6-qtdeclarative-devel
Requires:       bubblewrap
Requires:       xdg-dbus-proxy
Requires:       qt6-qtdeclarative
Requires:       qt6-qtsvg
Requires:       kf6-kirigami
Requires:       kf6-qqc2-desktop-style
Recommends:     zsync
Recommends:     libnotify

%description
appOFholding adds AppImages to your application menu, keeps them up to date, lets you change
how each one is launched, and can run them in a bubblewrap sandbox.

%build
make PROFILE=release

%install
make install PREFIX=%{_prefix} DESTDIR=%{buildroot} PROFILE=release

%files
%license LICENSE
%{_bindir}/appofholding
%{_bindir}/appofholding-gui
%{_datadir}/applications/io.github.appofholding.desktop
%{_datadir}/icons/hicolor/scalable/apps/io.github.appofholding.svg
%{_datadir}/metainfo/io.github.appofholding.metainfo.xml
%{_datadir}/doc/appofholding/
%{_mandir}/man1/appofholding*.1*
%{_datadir}/bash-completion/completions/appofholding
%{_datadir}/zsh/site-functions/_appofholding
%{_datadir}/fish/vendor_completions.d/appofholding.fish
%{_datadir}/licenses/appofholding/
%{_datadir}/uq/

%changelog
* Tue Dec 01 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.7-1
- File writes, program lookups and path decoding use uQ's uq-fs kit.

* Mon Nov 30 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.6-1
- Launcher files are synced to disk before they replace the old file.

* Sun Nov 22 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.5-1
- uQ's uq-theme 1.1.0 and one check for uQ's kits

* Sun Nov 22 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.4-1
- Crash records and problem codes for uQ's Settings > Problems

* Sat Nov 21 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.3-1
- Follow the uQ palette with a file watch instead of a once-a-second check

* Thu Nov 19 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.2-1
- Keep other launchers for an app working when an update renames its file

* Wed Nov 18 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.1-1
- Check uQ's theme only while the window is showing

* Tue Nov 17 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.12.0-1
- Follow uQ's theme by default, live

* Mon Nov 16 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.11.0-1
- AppImages page: add from a link and go back to an earlier version

* Mon Nov 16 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.10.0-1
- Scan AppImages with oysterAV before install and on demand

* Mon Nov 16 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.9.0-1
- New AppImages page in uQ Settings; appofholding config, --dry-run plans and --ndjson progress

* Sun Nov 15 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.8.1-1
- Readable radio buttons and check boxes in the Gruvbox themes

* Sun Nov 15 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.8.0-1
- Update apps from AppImages already on the computer (drop, import, update --from)
- Dropped AppImages move into the library by default, with Always move

* Sun Nov 15 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.7.1-1
- Settings tabs fit narrow windows; fixed "Tray & startup" label

* Sun Nov 15 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.7.0-1
- Settings for every app (default policy, kept versions, default sandbox)
- Tabbed settings, reorganised app pages, performance improvements

* Sun Nov 15 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.6.0-1
- Update sources for AppImages without update info, drag and drop, tray, uQ integration
- Sandbox hardening and audit fixes

* Fri Nov 06 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.5.0-1
- Suggestions for apps; icon and taskbar fixes

* Fri Nov 06 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.4.2-1
- Update appOFholding itself from its own window

* Fri Nov 06 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.4.1-1
- The interface no longer needs the exact Qt version it was built with

* Fri Nov 06 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.4.0-1
- Library views, release workflow, review fixes

* Thu Nov 05 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.3.0-1
- Import existing AppImages, redesigned interface

* Thu Nov 05 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.2.0-1
- Self-updater, new icon

* Thu Nov 05 2026 asafelobotomy <213836723+asafelobotomy@users.noreply.github.com> - 0.1.0-1
- First release
