package io.ewe.examples.componentexplorer

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SearchBarDefaults
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.core.view.WindowCompat
import io.github.ewe_studios.ui.ui.R as UiR
import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.android.AndroidResourceSource
import ewe.ui.compose.eweMaterialDarkColorScheme
import ewe.ui.compose.eweMaterialLightColorScheme
import ewe.ui.compose.EweBackHandler
import ewe.ui.compose.EweDesignStyle
import ewe.ui.compose.EweNotificationHost
import ewe.ui.compose.EweStartupView
import ewe.ui.compose.EweTheme
import ewe.ui.compose.LocalDarkTheme
import ewe.ui.compose.LocalDesignStyle
import ewe.ui.compose.LocalHiddenNodeIds
import ewe.ui.compose.LocalInsideVerticalScroll
import ewe.ui.compose.LocalScrollPositionStore
import ewe.ui.compose.RemoteEweScreen
import ewe.ui.compose.ScrollPositionStore
import ewe.ui.compose.findInAppBackNode
import ewe.ui.compose.rememberPersistedScrollState
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.NodeRecord
import ewe.ui.runtime.NodeStore
import ewe.ui.runtime.Property
import io.github.ewe_studios.ewe.core.NativeCore
import io.github.ewe_studios.ewe.core.NativePlatform
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull

private val DEFAULT_EXPLORER_ACTIONS = listOf(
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
)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        super.onCreate(savedInstanceState)
        val defaultServer = "http://10.0.2.2:8191/"
        val indexPath = intent.getStringExtra("index_path") ?: "/catalog/frame"
        val explicitActions = intent.getStringExtra("server_actions")
        val actions = if (explicitActions == null) {
            DEFAULT_EXPLORER_ACTIONS
        } else {
            explicitActions.split(",").filter(String::isNotBlank)
        }
        setContent {
            val theme = remember { EweTheme.fromAsset(assets, "native-theme.json") }
            val systemDark = isSystemInDarkTheme()
            var darkTheme by rememberSaveable { mutableStateOf(systemDark) }
            var designStyle by rememberSaveable { mutableStateOf(EweDesignStyle.MATERIAL) }
            val view = LocalView.current
            SideEffect {
                WindowCompat.getInsetsController(window, view).apply {
                    isAppearanceLightStatusBars = !darkTheme
                    isAppearanceLightNavigationBars = !darkTheme
                }
            }
            CompositionLocalProvider(
                LocalDarkTheme provides darkTheme,
                LocalDesignStyle provides designStyle,
            ) {
                MaterialTheme(
                    colorScheme = if (darkTheme) eweMaterialDarkColorScheme() else eweMaterialLightColorScheme(),
                ) {
                    Surface(
                        modifier = Modifier.fillMaxSize(),
                        color = explorerCanvasColor(designStyle, darkTheme),
                    ) {
                        var address by rememberSaveable {
                            mutableStateOf(intent.getStringExtra("server") ?: defaultServer)
                        }
                        val endpoint = address.toHttpUrlOrNull()
                        if (endpoint == null) {
                            EweStartupView(
                                "Invalid server address. Use an http or https address.",
                                Modifier.safeDrawingPadding(),
                                actionLabel = "Use default server",
                                onAction = { address = defaultServer },
                            )
                        } else if (actions.isEmpty()) {
                            RemoteEweScreen(
                                endpoint,
                                indexPath,
                                modifier = Modifier.safeDrawingPadding(),
                                theme = theme,
                            )
                        } else {
                            RemoteEweScreen(
                                endpoint,
                                indexPath,
                                { transport ->
                                    NativeCore.remote(NativePlatform.ANDROID, actions, transport).also { core ->
                                        core.installResources(AndroidResourceSource(assets))
                                    }
                                },
                                modifier = Modifier.fillMaxSize(),
                                theme = theme,
                            ) { store, bridge, renderNode ->
                                MobileExplorerHost(
                                    store = store,
                                    bridge = bridge,
                                    darkTheme = darkTheme,
                                    onToggleTheme = { darkTheme = !darkTheme },
                                    designStyle = designStyle,
                                    onToggleStyle = {
                                        designStyle = if (designStyle == EweDesignStyle.MATERIAL) {
                                            EweDesignStyle.GPUIKIT
                                        } else {
                                            EweDesignStyle.MATERIAL
                                        }
                                    },
                                    renderNode = renderNode,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

private data class CatalogEntry(
    val key: String,
    val title: String,
    val description: String,
    val openNodeId: UInt,
    val openValue: String,
)

private data class CategoryOption(
    val id: String,
    val label: String,
    val nodeId: UInt,
    val value: String,
)

private data class StoryEntry(
    val group: String,
    val title: String,
    val nodeId: UInt,
    val value: String,
)

@OptIn(ExperimentalMaterial3Api::class, ExperimentalComposeUiApi::class)
@Composable
private fun MobileExplorerHost(
    store: NodeStore,
    bridge: EventBridge,
    darkTheme: Boolean,
    onToggleTheme: () -> Unit,
    designStyle: EweDesignStyle,
    onToggleStyle: () -> Unit,
    renderNode: @Composable (UInt, Modifier) -> Unit,
) {
    val allNodes = collectNodes(store)
    val byId = remember(allNodes) {
        buildMap<String, NodeRecord> {
            for (node in allNodes) {
                val id = node.idName()
                if (id != null) put(id, node)
            }
        }
    }

    val componentsTab = byId["catalog-components"]
    val storiesTab = byId["catalog-stories"]
    val inCatalog = componentsTab != null || storiesTab != null

    val panelRegion = byId["panel-region"]
    val sidebar = byId["component-sidebar"]
    val detailOpen = panelRegion != null && panelRegion.children.isNotEmpty() &&
        (sidebar == null || sidebar.isHidden())

    var activeDetailTitle by rememberSaveable { mutableStateOf("") }
    var searchQuery by rememberSaveable { mutableStateOf("") }
    var selectedCategoryId by rememberSaveable { mutableStateOf("category-all") }
    val componentListState = rememberLazyListState()
    val storyListState = rememberLazyListState()
    val scrollStore = LocalScrollPositionStore.current ?: remember { ScrollPositionStore() }

    val canvasColor = explorerCanvasColor(designStyle, darkTheme)
    if (!inCatalog) {
        val storyBackNode = findInAppBackNode(store)
        val storyKey = byId.keys.firstOrNull { it.endsWith("-case") } ?: "story-screen"
        val storyTitle = findHeadingText(
            store,
            store.record(1u) ?: allNodes.firstOrNull() ?: return,
        ).ifBlank { "Component Explorer" }
        EweBackHandler(
            store = store,
            bridge = bridge,
            rootId = 1u,
            onBackDispatched = { activeDetailTitle = "" },
        )
        Scaffold(
            modifier = Modifier.semantics { testTagsAsResourceId = true },
            containerColor = canvasColor,
            topBar = {
                TopAppBar(
                    title = {
                        Text(
                            storyTitle,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    },
                    navigationIcon = {
                        if (storyBackNode != null) {
                            TextButton(
                                onClick = {
                                    activeDetailTitle = ""
                                    bridge.send(EventId.TAP, storyBackNode.id, storyBackNode.valueProp())
                                },
                                modifier = Modifier.testTag("mobile-detail-back"),
                            ) {
                                Text("←", style = MaterialTheme.typography.titleLarge)
                            }
                        }
                    },
                    actions = {
                        StyleToggleAction(designStyle, onToggleStyle)
                        ThemeToggleAction(darkTheme, onToggleTheme)
                    },
                    colors = TopAppBarDefaults.topAppBarColors(
                        containerColor = if (designStyle == EweDesignStyle.GPUIKIT) canvasColor else MaterialTheme.colorScheme.background,
                        scrolledContainerColor = if (designStyle == EweDesignStyle.GPUIKIT) canvasColor else MaterialTheme.colorScheme.surfaceContainer,
                        titleContentColor = MaterialTheme.colorScheme.onSurface,
                        navigationIconContentColor = MaterialTheme.colorScheme.onSurface,
                        actionIconContentColor = MaterialTheme.colorScheme.onSurface,
                    ),
                )
            },
        ) { padding ->
            val storyScroll = rememberPersistedScrollState("story:$storyKey")
            EweNotificationHost(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding),
            ) {
                CompositionLocalProvider(LocalInsideVerticalScroll provides true) {
                    Column(
                        Modifier
                            .fillMaxSize()
                            .verticalScroll(storyScroll),
                    ) {
                        renderNode(1u, Modifier.fillMaxWidth())
                        Spacer(Modifier.height(24.dp))
                    }
                }
            }
        }
        return
    }

    if (detailOpen) {
        val region = panelRegion
        val backNode = findInAppBackNode(store, region.id)
        val detailTitle = activeDetailTitle.ifBlank {
            findHeadingText(store, region).ifBlank { "Component" }
        }
        EweBackHandler(
            store = store,
            bridge = bridge,
            rootId = 1u,
            onBackDispatched = { activeDetailTitle = "" },
        )
        Scaffold(
            modifier = Modifier.semantics { testTagsAsResourceId = true },
            containerColor = canvasColor,
            topBar = {
                TopAppBar(
                    title = {
                        Text(
                            detailTitle,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    },
                    navigationIcon = {
                        if (backNode != null) {
                            TextButton(
                                onClick = {
                                    activeDetailTitle = ""
                                    bridge.send(EventId.TAP, backNode.id, backNode.valueProp())
                                },
                                modifier = Modifier.testTag("mobile-detail-back"),
                            ) {
                                Text("←", style = MaterialTheme.typography.titleLarge)
                            }
                        }
                    },
                    actions = {
                        StyleToggleAction(designStyle, onToggleStyle)
                        ThemeToggleAction(darkTheme, onToggleTheme)
                    },
                    colors = TopAppBarDefaults.topAppBarColors(
                        containerColor = if (designStyle == EweDesignStyle.GPUIKIT) canvasColor else MaterialTheme.colorScheme.background,
                        scrolledContainerColor = if (designStyle == EweDesignStyle.GPUIKIT) canvasColor else MaterialTheme.colorScheme.surfaceContainer,
                        titleContentColor = MaterialTheme.colorScheme.onSurface,
                        navigationIconContentColor = MaterialTheme.colorScheme.onSurface,
                        actionIconContentColor = MaterialTheme.colorScheme.onSurface,
                    ),
                )
            },
        ) { padding ->
            val detailScroll = key(detailTitle) {
                rememberPersistedScrollState("detail:$detailTitle")
            }
            val hiddenDetailIds = setOfNotNull(
                backNode?.id,
                byId["catalog-title"]?.id,
                byId["catalog-intro"]?.id,
                byId["catalog-sections"]?.id,
            )
            EweNotificationHost(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding),
            ) {
                CompositionLocalProvider(
                    LocalInsideVerticalScroll provides true,
                    LocalHiddenNodeIds provides hiddenDetailIds,
                ) {
                    Column(
                        Modifier
                            .fillMaxSize()
                            .verticalScroll(detailScroll)
                            .padding(horizontal = 8.dp, vertical = 8.dp),
                    ) {
                        renderNode(region.id, Modifier.fillMaxWidth())
                        Spacer(Modifier.height(24.dp))
                    }
                }
            }
        }
        return
    }

    val componentSection = byId["component-section"]
    val storySection = byId["story-section"]
    val showingStories = storySection != null && !storySection.isHidden() &&
        (componentSection == null || componentSection.isHidden())

    val entries = remember(allNodes) { extractComponentEntries(store, byId["catalog-content"]) }
    val categories = remember(allNodes) { extractCategories(allNodes, showingStories) }
    val stories = remember(allNodes) { extractStoryEntries(store, storySection) }

    val filteredEntries = remember(entries, searchQuery) {
        val q = searchQuery.trim().lowercase()
        if (q.isEmpty()) entries
        else entries.filter {
            it.title.lowercase().contains(q) ||
                it.description.lowercase().contains(q) ||
                it.key.lowercase().contains(q)
        }
    }

    val filteredStories = remember(stories, searchQuery) {
        val q = searchQuery.trim().lowercase()
        if (q.isEmpty()) stories
        else stories.filter {
            it.title.lowercase().contains(q) || it.group.lowercase().contains(q)
        }
    }

    Scaffold(
        modifier = Modifier.semantics { testTagsAsResourceId = true },
        containerColor = canvasColor,
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        "Component Explorer",
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.SemiBold,
                    )
                },
                actions = {
                    StyleToggleAction(designStyle, onToggleStyle)
                    ThemeToggleAction(darkTheme, onToggleTheme)
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = if (designStyle == EweDesignStyle.GPUIKIT) canvasColor else MaterialTheme.colorScheme.background,
                    scrolledContainerColor = if (designStyle == EweDesignStyle.GPUIKIT) canvasColor else MaterialTheme.colorScheme.surfaceContainer,
                    titleContentColor = MaterialTheme.colorScheme.onSurface,
                    navigationIconContentColor = MaterialTheme.colorScheme.onSurface,
                    actionIconContentColor = MaterialTheme.colorScheme.onSurface,
                ),
            )
        },
    ) { padding ->
        Column(
            Modifier
                .fillMaxSize()
                .padding(padding),
        ) {
            MobileCatalogSearchBar(
                query = searchQuery,
                onQueryChange = { searchQuery = it },
                placeholder = if (showingStories) "Search stories" else "Search components",
                designStyle = designStyle,
                darkTheme = darkTheme,
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 6.dp)
                    .testTag("mobile-catalog-search"),
            )

            LazyColumn(
                state = if (showingStories) storyListState else componentListState,
                modifier = Modifier
                    .fillMaxSize()
                    .testTag(if (showingStories) "mobile-story-list" else "mobile-component-list"),
                contentPadding = PaddingValues(top = 4.dp, bottom = 16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                item(key = "catalog-section-tabs") {
                    SingleChoiceSegmentedButtonRow(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 4.dp),
                    ) {
                        SegmentedButton(
                            selected = !showingStories,
                            onClick = {
                                searchQuery = ""
                                selectedCategoryId = "category-all"
                                componentsTab?.let { bridge.send(EventId.TAP, it.id, it.valueProp()) }
                            },
                            shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
                        ) {
                            Text("Components")
                        }
                        SegmentedButton(
                            selected = showingStories,
                            onClick = {
                                searchQuery = ""
                                selectedCategoryId = "story-category-all"
                                storiesTab?.let { bridge.send(EventId.TAP, it.id, it.valueProp()) }
                            },
                            shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
                        ) {
                            Text("Stories")
                        }
                    }
                }

                if (categories.isNotEmpty()) {
                    item(key = "catalog-category-chips") {
                        LazyRow(
                            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 2.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            items(categories, key = { it.id }) { category ->
                                FilterChip(
                                    selected = selectedCategoryId == category.id,
                                    onClick = {
                                        selectedCategoryId = category.id
                                        bridge.send(EventId.TAP, category.nodeId, category.value)
                                    },
                                    label = { Text(category.label) },
                                )
                            }
                        }
                    }
                }

                if (!showingStories) {
                    if (filteredEntries.isEmpty()) {
                        item(key = "empty-components") {
                            Text(
                                "No matching components",
                                style = MaterialTheme.typography.bodyLarge,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(horizontal = 32.dp, vertical = 16.dp),
                            )
                        }
                    } else {
                        items(filteredEntries, key = { it.key }) { entry ->
                            MobileCatalogRow(
                                title = entry.title,
                                description = entry.description,
                                tag = "mobile-item-${entry.key}",
                                designStyle = designStyle,
                                darkTheme = darkTheme,
                                modifier = Modifier.padding(horizontal = 16.dp),
                                onClick = {
                                    scrollStore.clear("detail:${entry.title}")
                                    activeDetailTitle = entry.title
                                    bridge.send(EventId.TAP, entry.openNodeId, entry.openValue)
                                },
                            )
                        }
                    }
                } else {
                    if (filteredStories.isEmpty()) {
                        item(key = "empty-stories") {
                            Text(
                                "No matching stories",
                                style = MaterialTheme.typography.bodyLarge,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(horizontal = 32.dp, vertical = 16.dp),
                            )
                        }
                    } else {
                        items(filteredStories, key = { "${it.group}-${it.nodeId}" }) { story ->
                            MobileCatalogRow(
                                title = story.title,
                                description = story.group,
                                tag = "mobile-story-${story.nodeId}",
                                designStyle = designStyle,
                                darkTheme = darkTheme,
                                modifier = Modifier.padding(horizontal = 16.dp),
                                onClick = {
                                    activeDetailTitle = story.title
                                    bridge.send(EventId.TAP, story.nodeId, story.value)
                                },
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun explorerCanvasColor(designStyle: EweDesignStyle, darkTheme: Boolean): Color =
    if (designStyle == EweDesignStyle.GPUIKIT) {
        if (darkTheme) Color(0xFF09090B) else Color(0xFFE4E5EA)
    } else {
        if (darkTheme) MaterialTheme.colorScheme.surface else MaterialTheme.colorScheme.surfaceDim
    }

@Composable
private fun explorerCardColor(designStyle: EweDesignStyle, darkTheme: Boolean): Color =
    if (designStyle == EweDesignStyle.GPUIKIT) {
        if (darkTheme) Color(0xFF18181B) else Color(0xFFF7F7FA)
    } else {
        MaterialTheme.colorScheme.surfaceContainerLow
    }

@Composable
private fun explorerCardBorderColor(designStyle: EweDesignStyle, darkTheme: Boolean): Color =
    if (designStyle == EweDesignStyle.GPUIKIT) {
        if (darkTheme) Color(0xFF3F3F46) else Color(0xFFC4C6CE)
    } else {
        MaterialTheme.colorScheme.outlineVariant
    }

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun MobileCatalogSearchBar(
    query: String,
    onQueryChange: (String) -> Unit,
    placeholder: String,
    designStyle: EweDesignStyle,
    darkTheme: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val isMaterial = designStyle == EweDesignStyle.MATERIAL
    val containerColor = if (isMaterial) {
        SearchBarDefaults.colors().containerColor
    } else {
        explorerCardColor(designStyle, darkTheme)
    }
    val shape = if (isMaterial) CircleShape else RoundedCornerShape(8.dp)
    val border = if (isMaterial) {
        null
    } else {
        BorderStroke(1.dp, explorerCardBorderColor(designStyle, darkTheme))
    }
    val minHeight = if (isMaterial) 56.dp else 44.dp
    val textStyle = MaterialTheme.typography.bodyLarge.copy(
        color = MaterialTheme.colorScheme.onSurface,
    )

    Surface(
        modifier = modifier.heightIn(min = minHeight),
        shape = shape,
        color = containerColor,
        border = border,
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 16.dp, end = 8.dp, top = 8.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                painter = painterResource(UiR.drawable.ewe_search),
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(20.dp),
            )
            Spacer(Modifier.width(12.dp))
            val keyboardController = LocalSoftwareKeyboardController.current
            BasicTextField(
                value = query,
                onValueChange = onQueryChange,
                modifier = Modifier.weight(1f),
                singleLine = true,
                textStyle = textStyle,
                cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { keyboardController?.hide() }),
                decorationBox = { innerTextField ->
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 4.dp),
                        contentAlignment = Alignment.CenterStart,
                    ) {
                        if (query.isEmpty()) {
                            Text(
                                text = placeholder,
                                style = textStyle.copy(
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                ),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        innerTextField()
                    }
                },
            )
            if (query.isNotEmpty()) {
                IconButton(
                    onClick = { onQueryChange("") },
                    modifier = Modifier.size(36.dp),
                ) {
                    Icon(
                        painter = painterResource(UiR.drawable.ewe_clear),
                        contentDescription = "Clear search",
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(20.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun StyleToggleAction(designStyle: EweDesignStyle, onToggle: () -> Unit) {
    val label = if (designStyle == EweDesignStyle.MATERIAL) "Material" else "GPUIKit"
    Surface(
        onClick = onToggle,
        modifier = Modifier
            .padding(end = 4.dp)
            .testTag("mobile-style-toggle")
            .semantics { role = Role.Button },
        shape = RoundedCornerShape(if (designStyle == EweDesignStyle.MATERIAL) 20.dp else 6.dp),
        color = if (designStyle == EweDesignStyle.MATERIAL) {
            MaterialTheme.colorScheme.secondaryContainer
        } else {
            MaterialTheme.colorScheme.surface
        },
        border = if (designStyle == EweDesignStyle.MATERIAL) {
            null
        } else {
            BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
        },
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = FontWeight.Medium,
            color = if (designStyle == EweDesignStyle.MATERIAL) {
                MaterialTheme.colorScheme.onSecondaryContainer
            } else {
                MaterialTheme.colorScheme.onSurface
            },
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
        )
    }
}

@Composable
private fun ThemeToggleAction(darkTheme: Boolean, onToggle: () -> Unit) {
    TextButton(
        onClick = onToggle,
        modifier = Modifier.testTag("mobile-theme-toggle"),
    ) {
        Text(
            if (darkTheme) "Light" else "Dark",
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Medium,
        )
    }
}

@Composable
private fun MobileCatalogRow(
    title: String,
    description: String,
    tag: String,
    designStyle: EweDesignStyle = EweDesignStyle.MATERIAL,
    darkTheme: Boolean = false,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val isMaterial = designStyle == EweDesignStyle.MATERIAL
    Surface(
        onClick = onClick,
        modifier = modifier
            .fillMaxWidth()
            .sizeIn(minHeight = 72.dp)
            .testTag(tag)
            .semantics { role = Role.Button },
        shape = RoundedCornerShape(if (isMaterial) 16.dp else 8.dp),
        color = explorerCardColor(designStyle, darkTheme),
        border = BorderStroke(1.dp, explorerCardBorderColor(designStyle, darkTheme)),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (description.isNotBlank()) {
                    Spacer(Modifier.height(4.dp))
                    Text(
                        text = description,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            Spacer(Modifier.width(12.dp))
            Text(
                text = "›",
                style = MaterialTheme.typography.headlineSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

private fun NodeRecord.idName(): String? = props[PropId.ID]?.label
private fun NodeRecord.valueProp(): String = props[PropId.VALUE]?.label.orEmpty()
private fun NodeRecord.classes(): String = props[PropId.UTILITY_CLASSES]?.label.orEmpty()
private fun NodeRecord.isHidden(): Boolean = (props[PropId.HIDDEN] as? Property.Flag)?.value == true

private fun collectNodes(store: NodeStore, rootId: UInt = 1u): List<NodeRecord> {
    val result = mutableListOf<NodeRecord>()
    val stack = ArrayDeque<UInt>()
    stack.addLast(rootId)
    while (stack.isNotEmpty()) {
        val current = store.record(stack.removeFirst()) ?: continue
        result.add(current)
        for (child in current.children) stack.addLast(child)
    }
    return result
}

private fun extractComponentEntries(store: NodeStore, content: NodeRecord?): List<CatalogEntry> {
    if (content == null) return emptyList()
    val entries = mutableListOf<CatalogEntry>()
    for (childId in content.children) {
        val card = store.record(childId) ?: continue
        val cardId = card.idName().orEmpty()
        if (!cardId.startsWith("gallery-card-")) continue
        val key = cardId.removePrefix("gallery-card-")
        val descendants = collectNodes(store, card.id)
        val openButton = descendants.firstOrNull {
            it.kind == NodeKind.BUTTON && it.idName() == key
        } ?: continue
        val title = descendants.firstOrNull { it.idName() == "gallery-title-$key" }?.text.orEmpty()
            .ifBlank { key }
        val description = descendants.firstOrNull {
            it.classes().contains("explorer-card-description")
        }?.text.orEmpty()
        entries.add(
            CatalogEntry(
                key = key,
                title = title,
                description = description,
                openNodeId = openButton.id,
                openValue = openButton.valueProp(),
            ),
        )
    }
    return entries.sortedBy { it.title.lowercase() }
}

private fun extractCategories(nodes: List<NodeRecord>, stories: Boolean): List<CategoryOption> {
    val prefix = if (stories) "story-category-" else "category-"
    val seen = LinkedHashSet<String>()
    val options = mutableListOf<CategoryOption>()
    for (node in nodes) {
        val id = node.idName().orEmpty()
        if (!id.startsWith(prefix) || !seen.add(id)) continue
        val label = node.text.orEmpty().ifBlank { node.props[PropId.A11Y_LABEL]?.label.orEmpty() }
            .ifBlank { id.removePrefix(prefix).replaceFirstChar { it.uppercaseChar() } }
        options.add(CategoryOption(id = id, label = label, nodeId = node.id, value = node.valueProp()))
    }
    return options
}

private fun extractStoryEntries(store: NodeStore, section: NodeRecord?): List<StoryEntry> {
    if (section == null) return emptyList()
    val entries = mutableListOf<StoryEntry>()
    val nodes = collectNodes(store, section.id)
    for (node in nodes) {
        if (!node.classes().contains("explorer-story-group")) continue
        val groupNodes = collectNodes(store, node.id)
        val groupTitle = groupNodes.firstOrNull {
            it.classes().contains("explorer-story-group-title")
        }?.text.orEmpty().ifBlank { "Story" }
        for (item in groupNodes) {
            val label = item.text.orEmpty()
            if (item.kind == NodeKind.BUTTON && label.isNotBlank()) {
                entries.add(StoryEntry(group = groupTitle, title = label, nodeId = item.id, value = item.valueProp()))
            }
        }
    }
    return entries.sortedBy { it.title.lowercase() }
}

private fun findHeadingText(store: NodeStore, panelRegion: NodeRecord): String {
    val nodes = collectNodes(store, panelRegion.id)
    return nodes.firstOrNull {
        it.kind == NodeKind.NAVIGATION_TITLE || it.classes().contains("explorer-detail-title") ||
            it.classes().contains("explorer-case-heading")
    }?.text.orEmpty()
}
