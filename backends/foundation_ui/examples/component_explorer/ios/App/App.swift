import EweUI
import SwiftUI

@main struct component_explorerApp: App {
    private static let defaultServer = "http://127.0.0.1:8191"
    private static let defaultIndexPath = "/catalog/frame"
    private static let defaultActions = [
        "activate_explorer_button",
        "app_menu_command",
        "app_menu_open",
        "browse_explorer_carousel",
        "change_attachment",
        "change_explorer_checkbox",
        "change_explorer_collection_rows",
        "change_explorer_collection_sample",
        "change_explorer_data_table_gallery",
        "change_explorer_dialog",
        "change_explorer_empty_gallery",
        "change_explorer_language_sample",
        "change_explorer_list_gallery",
        "change_explorer_message_sample",
        "change_explorer_navigation_gesture",
        "change_explorer_navigation_sample",
        "change_explorer_notification",
        "change_explorer_overlay_sample",
        "change_explorer_popover",
        "change_explorer_sample_share",
        "change_explorer_scrollbar_gallery",
        "change_explorer_shell",
        "change_explorer_status_bar",
        "change_explorer_switch",
        "change_explorer_virtual_list_gallery",
        "change_explorer_visual_sample",
        "change_interrupt_task",
        "change_language",
        "component_catalog",
        "edit_explorer_message_sample",
        "explorer_form_action",
        "explorer_forms_change",
        "explorer_forms_command",
        "explorer_icon_gallery",
        "explorer_input_group_action",
        "explorer_label_gallery",
        "explorer_layout_direction_gallery",
        "explorer_live_region_gallery",
        "explorer_marker_gallery",
        "explorer_navigation",
        "explorer_otp_input_action",
        "explorer_settings_change",
        "explorer_settings_command",
        "explorer_sheet_action",
        "explorer_textarea_action",
        "explorer_theme_colors_gallery",
        "explorer_tooltip_change",
        "inspect_explorer_welcome_link",
        "move_visual",
        "navigate_collection",
        "open_collection",
        "open_interrupt_case",
        "open_language",
        "open_language_file",
        "open_message",
        "open_order",
        "open_settings",
        "open_visuals",
        "open_workspace",
        "product_updates",
        "refresh_language_files",
        "refresh_message",
        "reset_settings",
        "scroll_explorer_message_scroller",
        "search_explorer_catalog",
        "search_explorer_label",
        "select_collection_row",
        "select_explorer_category",
        "select_explorer_panel",
        "select_explorer_section",
        "select_explorer_tab",
        "select_workspace_tab",
        "submit_explorer_input",
        "submit_order",
        "toggle_explorer_sidebar_tab",
        "toggle_explorer_theme",
        "workspace_more_tabs",
    ]
    private let indexPath = ProcessInfo.processInfo.environment["EWE_INDEX_PATH"] ?? defaultIndexPath
    private let actions: [String] = {
        let raw = ProcessInfo.processInfo.environment["EWE_SERVER_ACTIONS"] ?? ""
        let parsed = raw.split(separator: ",").map(String.init)
        return parsed.isEmpty ? defaultActions : parsed
    }()
    private let theme: EweTheme = {
        (try? EweTheme(resource: "native-theme", subdirectory: "EweResources")) ?? EweTheme()
    }()
    @State private var address = ProcessInfo.processInfo.environment["EWE_SERVER"] ?? defaultServer
    @State private var preferredScheme: ColorScheme?
    @State private var designStyle: EweDesignStyle = {
        let raw = ProcessInfo.processInfo.environment["EWE_DESIGN_STYLE"]?.lowercased()
        return raw == "gpuikit" ? .gpuiKit : .appleIOS
    }()

    var body: some Scene {
        WindowGroup {
            content
                .preferredColorScheme(preferredScheme)
                .environment(\.eweDesignStyle, designStyle)
                .environment(\.eweToggleAppearance) { current in
                    preferredScheme = current == .dark ? .light : .dark
                }
                .environment(\.eweToggleDesignStyle) { current in
                    designStyle = current == .appleIOS ? .gpuiKit : .appleIOS
                }
        }
    }

    @ViewBuilder private var content: some View {
        if let endpoint = URL(string: address), let host = endpoint.host, !host.isEmpty,
           let scheme = endpoint.scheme?.lowercased(), ["http", "https"].contains(scheme) {
            if actions.isEmpty {
                ServerScreen(readOnlyAt: endpoint, initial: indexPath, theme: theme)
            } else {
                ServerScreen(base: endpoint, initial: indexPath, actions: actions, theme: theme)
                    #if DEBUG
                    .modifier(VoiceOverObservation())
                    #endif
            }
        } else {
            EweStartupView("Connecting", issue: "Invalid server address. Use an http or https address.",
                           retryTitle: "Use default server") { address = Self.defaultServer }
        }
    }
}