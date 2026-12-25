## Specifications

- The project has the goal of creating an engine that can customize the linux desktop environment, like creating new dock styles, themes, and widgets, as well, creating wallpapers that can be animated or interactive.
- The engine will be separated into two distinct parts: the core engine and the runtime for the widgets.
- The core engine will be written in rust, using the GTK4 and gtk4-layer-shell libraries, and will be responsible for managing the desktop environment, including the dock, themes, and wallpapers.
- We then, must embed a lightweight JavaScript runtime into the engine, which will be responsible for executing the widgets and providing an API for them to interact with the desktop environment. This way users can create stuff without the need to recompile the whole engine.
- This projetct will be heavily focused on debian-based distributions
- Even with a standalone engine, different desktop environments handle app tracking and system trays differently. You will need to build adapters for three things:
1. Window Tracking (Showing open apps on the dock):
	• X11: Read _NET_CLIENT_LIST via Xlib/XCB to see open windows and icons.
	• Wayland (wlroots/COSMIC/KDE): Use the wlr-foreign-toplevel-management protocol to track open windows and minimize/focus them.
	• GNOME Wayland: Because GNOME restricts protocols for security, you’ll either need a tiny companion GNOME extension that exposes open windows over D-Bus, or rely on .desktop file launching only.
2. App Launching:
	• Parse standard .desktop files located in /usr/share/applications and ~/.local/share/applications. This is 100% universal across all Debian distros.
3. System Info & Media Widgets:
	• Use D-Bus for everything. MPRIS (media controls), UPower (battery), and NetworkManager all use standardized D-Bus interfaces across Debian, Ubuntu, Mint, and Pop!_OS.

## Features

- One theme for each season, with the ability to change automatically based on the date.
- A little dog animated, that will roam above the dock, and go back to its bed (with is the icon on the dock) when the user is inactive for a while. The dog will also react to the user’s actions, like barking when the user opens a new app, or wagging its tail when the user hovers over it.
- The dock will have a customizable layout, allowing users to choose between different styles, such as a classic dock, a centered dock, or a vertical dock. Users will also be able to adjust the size and spacing of the icons, as well as the transparency and blur effects of the dock background.
- The engine will support a variety of widgets, including weather, clock, calendar, system monitor, and media controls. Users will be able to add, remove, and customize these widgets to their liking.
- The engine will support animated and interactive wallpapers, allowing users to choose from a variety of pre-made wallpapers or create their own using the provided API. Users will be able to adjust the speed, direction, and behavior of the animations, as well as add interactive elements such as buttons or sliders.
- The engine will provide a simple and intuitive API for developers to create their own widgets and wallpapers using JavaScript. The API will allow developers to access system information, interact with the desktop environment, and create custom animations and interactions.
- The engine will be designed to be lightweight and efficient, minimizing resource usage and ensuring smooth performance even on lower-end hardware.
- For default, the engine will come with a set of pre-made themes, widgets, and wallpapers, but users will be able to download and install additional content from a centralized repository or create their own and share them with the community.