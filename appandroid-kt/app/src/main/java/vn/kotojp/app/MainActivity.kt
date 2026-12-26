package vn.kotojp.app

import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import vn.kotojp.app.ui.screens.CoursesScreen
import vn.kotojp.app.ui.screens.DictionaryScreen
import vn.kotojp.app.ui.screens.HomeScreen
import vn.kotojp.app.ui.screens.PracticeScreen
import vn.kotojp.app.ui.screens.StatsScreen
import vn.kotojp.app.ui.theme.KotoTheme

private data class NavTabItem(val label: String, val iconRes: Int, val idx: Int)

private val NAV_ITEMS = listOf(
    NavTabItem("Hôm nay", R.drawable.ic_ui_home, 0),
    NavTabItem("Tra cứu", R.drawable.ic_ui_search, 1),
    NavTabItem("Luyện tập", R.drawable.ic_ui_layers, 2),
    NavTabItem("Khóa học", R.drawable.ic_ui_book, 3),
    NavTabItem("Thống kê", R.drawable.ic_ui_bar_chart, 4)
)

class MainActivity : ComponentActivity() {
    private val vm: KotoJpViewModel by viewModels()
    private val pendingTabIntent = mutableStateOf<String?>(null)

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        pendingTabIntent.value = intent.getStringExtra("open_tab")
    }

    @OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        pendingTabIntent.value = intent?.getStringExtra("open_tab")

        setContent {
            val state by vm.ui.collectAsStateWithLifecycle()
            var currentTab by rememberSaveable { mutableIntStateOf(0) }

            var practiceInitialMode by rememberSaveable { mutableIntStateOf(0) }
            var practiceNavNonce by rememberSaveable { mutableIntStateOf(0) }

            var dictInitialQuery by rememberSaveable { mutableStateOf("") }
            var dictInitialLesson by rememberSaveable { mutableIntStateOf(-1) }
            var dictNavNonce by rememberSaveable { mutableIntStateOf(0) }

            // Handle deep-links from Home Widget or Reminder Notification
            val deepTab by pendingTabIntent
            LaunchedEffect(deepTab) {
                when (deepTab) {
                    "practice" -> {
                        vm.loadDueCards(-1)
                        practiceInitialMode = 0
                        practiceNavNonce += 1
                        currentTab = 2
                        pendingTabIntent.value = null
                    }
                    "dictionary" -> {
                        currentTab = 1
                        pendingTabIntent.value = null
                    }
                }
            }

            // Keep system status & navigation bar icon contrast matched to app Dark/Light theme!
            LaunchedEffect(state.darkMode) {
                val style = if (state.darkMode) {
                    SystemBarStyle.dark(Color.TRANSPARENT)
                } else {
                    SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
                }
                enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
            }

            KotoTheme(darkTheme = state.darkMode) {
                when {
                    state.initError != null -> {
                        Box(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(24.dp),
                            contentAlignment = Alignment.Center
                        ) {
                            Column(
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(12.dp)
                            ) {
                                Text(
                                    "Không thể khởi động KotoJP",
                                    fontWeight = FontWeight.Bold,
                                    fontSize = 18.sp
                                )
                                Text(
                                    state.initError ?: "",
                                    fontSize = 13.5.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    textAlign = TextAlign.Center
                                )
                                Button(onClick = { vm.retryInit() }) {
                                    Text("Thử lại")
                                }
                            }
                        }
                    }
                    !state.ready -> {
                        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                            CircularProgressIndicator()
                        }
                    }
                    else -> {
                        val imeVisible = WindowInsets.isImeVisible
                        Scaffold(
                            topBar = {
                                // Zen-Clean TopAppBar: title + Dark Mode toggle ONLY (zero ambiguous pills!)
                                TopAppBar(
                                    title = {
                                        Row(
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                                        ) {
                                            Image(
                                                painter = painterResource(R.drawable.ic_brand_badge),
                                                contentDescription = "KotoJP",
                                                modifier = Modifier.size(24.dp)
                                            )
                                            Text(
                                                text = NAV_ITEMS[currentTab].label,
                                                fontWeight = FontWeight.ExtraBold,
                                                fontSize = 20.sp,
                                                maxLines = 1,
                                                softWrap = false,
                                                overflow = TextOverflow.Ellipsis
                                            )
                                        }
                                    },
                                    actions = {
                                        IconButton(onClick = {
                                            startActivity(Intent(this@MainActivity, QuickLookupActivity::class.java))
                                        }) {
                                            Icon(
                                                painterResource(R.drawable.ic_ui_search),
                                                contentDescription = "Tra nhanh",
                                                modifier = Modifier.size(21.dp)
                                            )
                                        }
                                        IconButton(onClick = { vm.toggleDarkMode() }) {
                                            Icon(
                                                painterResource(if (state.darkMode) R.drawable.ic_ui_sun else R.drawable.ic_ui_moon),
                                                contentDescription = if (state.darkMode) "Chuyển sang chế độ sáng" else "Chuyển sang chế độ tối",
                                                modifier = Modifier.size(21.dp)
                                            )
                                        }
                                    },
                                    colors = TopAppBarDefaults.topAppBarColors(
                                        containerColor = MaterialTheme.colorScheme.background
                                    )
                                )
                            },
                            bottomBar = {
                                if (!imeVisible) {
                                    NavigationBar {
                                        NAV_ITEMS.forEach { item ->
                                            NavigationBarItem(
                                                selected = currentTab == item.idx,
                                                onClick = { currentTab = item.idx },
                                                icon = {
                                                    Icon(
                                                        painterResource(item.iconRes),
                                                        contentDescription = item.label,
                                                        modifier = Modifier.size(21.dp)
                                                    )
                                                },
                                                label = {
                                                    Text(
                                                        text = item.label,
                                                        fontSize = 10.5.sp,
                                                        maxLines = 1,
                                                        softWrap = false,
                                                        overflow = TextOverflow.Ellipsis
                                                    )
                                                },
                                                alwaysShowLabel = true
                                            )
                                        }
                                    }
                                }
                            }
                        ) { innerPadding ->
                            Column(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .padding(innerPadding)
                                    .consumeWindowInsets(innerPadding)
                                    .imePadding()
                            ) {
                                if (state.ttsMissingVoice && !state.ttsNoticeDismissed) {
                                    Surface(
                                        color = MaterialTheme.colorScheme.secondaryContainer,
                                        modifier = Modifier.fillMaxWidth()
                                    ) {
                                        Row(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .padding(horizontal = 14.dp, vertical = 6.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.SpaceBetween
                                        ) {
                                            Text(
                                                text = "Điện thoại chưa tải giọng đọc tiếng Nhật (vào Cài đặt → Chuyển văn bản thành giọng nói để tải thêm).",
                                                fontSize = 12.sp,
                                                color = MaterialTheme.colorScheme.onSecondaryContainer,
                                                modifier = Modifier.weight(1f).padding(end = 6.dp)
                                            )
                                            IconButton(
                                                onClick = { vm.dismissTtsNotice() },
                                                modifier = Modifier.size(32.dp)
                                            ) {
                                                Icon(
                                                    painterResource(R.drawable.ic_ui_close),
                                                    contentDescription = "Đóng",
                                                    modifier = Modifier.size(16.dp),
                                                    tint = MaterialTheme.colorScheme.onSecondaryContainer
                                                )
                                            }
                                        }
                                    }
                                }
                                Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                                    when (currentTab) {
                                        0 -> HomeScreen(
                                            state = state,
                                            onSetDailyGoal = { goal -> vm.setDailyGoal(goal) },
                                            onStartQuickReview = {
                                                vm.loadDueCards(-1)
                                                practiceInitialMode = 0
                                                practiceNavNonce += 1
                                                currentTab = 2
                                            },
                                            onPracticeLeeches = {
                                                vm.loadLeechCards()
                                                practiceInitialMode = 0
                                                practiceNavNonce += 1
                                                currentTab = 2
                                            },
                                            onStudyLesson = { lesson ->
                                                vm.loadLessonPracticeCards(lesson)
                                                practiceInitialMode = 0
                                                practiceNavNonce += 1
                                                currentTab = 2
                                            }
                                        )
                                        1 -> DictionaryScreen(
                                            state = state,
                                            vm = vm,
                                            initialQuery = dictInitialQuery,
                                            initialLesson = dictInitialLesson,
                                            navNonce = dictNavNonce
                                        )
                                        2 -> PracticeScreen(
                                            state = state,
                                            vm = vm,
                                            initialMode = practiceInitialMode,
                                            navNonce = practiceNavNonce,
                                            onBackHome = { currentTab = 0 }
                                        )
                                        3 -> CoursesScreen(
                                            state = state,
                                            onStudyLesson = { lesson ->
                                                vm.loadLessonPracticeCards(lesson)
                                                practiceInitialMode = 0
                                                practiceNavNonce += 1
                                                currentTab = 2
                                            },
                                            onOpenLessonVocab = { lesson ->
                                                dictInitialQuery = ""
                                                dictInitialLesson = lesson
                                                dictNavNonce += 1
                                                currentTab = 1
                                            }
                                        )
                                        4 -> StatsScreen(
                                            state = state,
                                            vm = vm,
                                            onPracticeLeeches = {
                                                vm.loadLeechCards()
                                                practiceInitialMode = 0
                                                practiceNavNonce += 1
                                                currentTab = 2
                                            },
                                            onOpenWordInDict = { kanji ->
                                                dictInitialQuery = kanji
                                                dictInitialLesson = -1
                                                dictNavNonce += 1
                                                currentTab = 1
                                            }
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
