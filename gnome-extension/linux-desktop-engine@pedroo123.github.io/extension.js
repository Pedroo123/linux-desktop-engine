// GNOME has no layer-shell, so this extension does its job for the two kinds
// of window the app opens, and reports open windows to the dock.

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';

import {Extension, InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Workspace} from 'resource:///org/gnome/shell/ui/workspace.js';

const APP = 'io.github.pedroo123.LinuxDesktopEngine.Session';
const PATH = '/io/github/pedroo123/LinuxDesktopEngine/Shell';
const GAP = 8;
const INTERFACE = `
<node>
  <interface name="io.github.pedroo123.LinuxDesktopEngine.Shell">
    <method name="List"><arg type="a(usbb)" direction="out"/></method>
    <method name="Activate"><arg type="u" direction="in"/></method>
    <method name="Minimize"><arg type="u" direction="in"/></method>
  </interface>
</node>`;

const isOurs = window => window.get_wm_class() === APP;

export default class DesktopEngineExtension extends Extension {
    enable() {
        this._tracked = new Map();
        this._strut = null;

        this._injections = new InjectionManager();
        // Keep our windows out of the overview and Alt+Tab.
        this._injections.overrideMethod(Workspace.prototype, '_isOverviewWindow',
            original => function (window) {
                return !isOurs(window) && original.call(this, window);
            });
        this._injections.overrideMethod(Meta.Display.prototype, 'get_tab_list',
            original => function (...args) {
                return original.apply(this, args).filter(window => !isOurs(window));
            });

        this._createdId = global.display.connect('window-created', (_, window) => this._adopt(window));
        this._restackedId = global.display.connect('restacked', () => this._lowerWallpapers());
        this._monitorsId = Main.layoutManager.connect('monitors-changed',
            () => this._tracked.forEach((_, window) => this._place(window)));
        global.get_window_actors().forEach(actor => this._adopt(actor.meta_window));
        Main.overview.dash.hide();

        this._bus = Gio.DBusExportedObject.wrapJSObject(INTERFACE, this);
        this._bus.export(Gio.DBus.session, PATH);
    }

    disable() {
        this._bus.unexport();
        this._bus = null;
        global.display.disconnect(this._createdId);
        global.display.disconnect(this._restackedId);
        Main.layoutManager.disconnect(this._monitorsId);
        this._tracked.forEach((ids, window) => ids.forEach(id => window.disconnect(id)));
        this._tracked.clear();
        this._injections.clear();
        this._injections = null;
        this._removeStrut();
        Main.overview.dash.show();
    }

    _adopt(window) {
        // The class and title may only be set after the window appears.
        GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            if (!this._tracked || this._tracked.has(window) || !isOurs(window))
                return GLib.SOURCE_REMOVE;
            const ids = [
                window.connect('notify::title', () => this._place(window)),
                window.connect('size-changed', () => this._place(window)),
                window.connect('notify::minimized', () => window.minimized && window.unminimize()),
                window.connect('unmanaged', () => {
                    this._tracked.delete(window);
                    if (window.title?.startsWith('lde-dock'))
                        this._removeStrut();
                }),
            ];
            this._tracked.set(window, ids);
            window.stick();
            this._place(window);
            return GLib.SOURCE_REMOVE;
        });
    }

    _place(window) {
        const [kind, edge, thickness] = (window.title ?? '').split('|');
        if (kind === 'lde-wallpaper') {
            const area = global.display.get_monitor_geometry(window.get_monitor());
            const frame = window.get_frame_rect();
            if (!frame.equal(area))
                window.move_resize_frame(false, area.x, area.y, area.width, area.height);
            window.lower();
        } else if (kind === 'lde-dock' && thickness) {
            this._placeDock(window, edge, Number(thickness));
        }
    }

    _placeDock(window, edge, thickness) {
        const monitor = global.display.get_primary_monitor();
        const area = global.display.get_monitor_geometry(monitor);
        const frame = window.get_frame_rect();
        const top = monitor === Main.layoutManager.primaryIndex ? Main.panel.height : 0;
        const x = {
            left: area.x + GAP,
            right: area.x + area.width - frame.width - GAP,
        }[edge] ?? area.x + Math.floor((area.width - frame.width) / 2);
        const y = {
            top: area.y + top + GAP,
            bottom: area.y + area.height - frame.height - GAP,
        }[edge] ?? area.y + Math.floor((area.height - frame.height) / 2);
        window.make_above();
        if (frame.x !== x || frame.y !== y)
            window.move_frame(true, x, y);
        // Zero while the dock is hidden or auto-hiding.
        if (thickness > 0)
            this._reserve(area, edge, thickness + GAP);
        else
            this._removeStrut();
    }

    // Stops maximized windows from covering the dock.
    _reserve(area, edge, size) {
        const rect = {
            top: [area.x, area.y, area.width, size],
            bottom: [area.x, area.y + area.height - size, area.width, size],
            left: [area.x, area.y, size, area.height],
            right: [area.x + area.width - size, area.y, size, area.height],
        }[edge];
        if (!rect)
            return;
        if (!this._strut) {
            this._strut = new St.Widget({reactive: false});
            Main.layoutManager.addChrome(this._strut, {affectsStruts: true, affectsInputRegion: false});
        }
        this._strut.set_position(rect[0], rect[1]);
        this._strut.set_size(rect[2], rect[3]);
    }

    _removeStrut() {
        if (this._strut) {
            Main.layoutManager.removeChrome(this._strut);
            this._strut.destroy();
            this._strut = null;
        }
    }

    _lowerWallpapers() {
        this._tracked.forEach((_, window) => {
            if (window.title === 'lde-wallpaper')
                window.lower();
        });
    }

    _windows() {
        return global.display.list_all_windows()
            .filter(window => !isOurs(window) && window.get_window_type() === Meta.WindowType.NORMAL);
    }

    // D-Bus methods.
    List() {
        const tracker = Shell.WindowTracker.get_default();
        return this._windows().map(window => [
            window.get_stable_sequence(),
            tracker.get_window_app(window)?.get_id().replace(/\.desktop$/, '') ?? window.get_wm_class() ?? '',
            window.has_focus(),
            window.is_fullscreen(),
        ]);
    }

    Activate(id) {
        const window = this._windows().find(w => w.get_stable_sequence() === id);
        if (window)
            Main.activateWindow(window);
    }

    Minimize(id) {
        this._windows().find(w => w.get_stable_sequence() === id)?.minimize();
    }
}
