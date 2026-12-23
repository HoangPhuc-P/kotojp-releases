package vn.kotojp.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import vn.kotojp.app.ui.screens.CoursesScreen
import vn.kotojp.app.ui.screens.DictionaryScreen
import vn.kotojp.app.ui.screens.HomeScreen
import vn.kotojp.app.ui.screens.PracticeScreen
import vn.kotojp.app.ui.screens.StatsSyncScreen
import vn.kotojp.app.ui.theme.KotoTheme

class MainActivity : ComponentActivity() {
    private val vm: KotoJpViewModel by viewModels()

    @OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val state by vm.ui.collectAsState()
            var currentTab by remember { mutableIntStateOf(0) }

            // Cross-tab navigation parameters
            var practiceInitialMode by remember { mutableIntStateOf(0) }
            var practiceNavNonce by remember { mutableIntStateOf(0) }

            var dictInitialQuery by remember { mutableStateOf("") }
            var dictInitialLesson by remember { mutableIntStateOf(-1) }
            var dictNavNonce by remember { mutableIntStateOf(0) }

            val tabTitles = listOf(
                "Hôm nay",
                "Tra cứu",
                "Luyện tập",
                "Khóa học",
                "Thống kê"
            )

            KotoTheme(darkTheme = state.darkMode) {
                if (!state.ready) {
                    Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                        CircularProgressIndicator()
                    }
                } else {
                    val imeVisible = WindowInsets.isImeVisible
                    Scaffold(
                        topBar = {
                            TopAppBar(
                                title = {
                                    Text(
                                        text = tabTitles[currentTab],
                                        fontWeight = FontWeight.ExtraBold,
                                        fontSize = 19.sp,
                                        maxLines = 1,
                                        softWrap = false,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                },
                                actions = {
                                    state.stats?.let { st ->
                                        Surface(
                                            shape = RoundedCornerShape(999.dp),
                                            color = MaterialTheme.colorScheme.primaryContainer
                                        ) {
                                            Text(
                                                text = "${st.streakDays}d · ${st.dueCount}",
                                                fontSize = 11.sp,
                                                fontWeight = FontWeight.Bold,
                                                maxLines = 1,
                                                softWrap = false,
                                                color = MaterialTheme.colorScheme.onPrimaryContainer,
                                                modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp)
                                            )
                                        }
                                        Spacer(Modifier.width(2.dp))
                                    }
                                    IconButton(onClick = { vm.toggleDarkMode() }) {
                                        Icon(
                                            painterResource(if (state.darkMode) R.drawable.ic_ui_sun else R.drawable.ic_ui_moon),
                                            contentDescription = "Đổi giao diện Sáng/Tối",
                                            modifier = Modifier.size(20.dp)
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
                                    val items = listOf(
                                        Triple("Hôm nay", R.drawable.ic_ui_home, 0),
                                        Triple("Tra cứu", R.drawable.ic_ui_search, 1),
                                        Triple("Luyện tập", R.drawable.ic_ui_layers, 2),
                                        Triple("Khóa học", R.drawable.ic_ui_book, 3),
                                        Triple("Thống kê", R.drawable.ic_ui_bar_chart, 4)
                                    )
                                    items.forEach { (label, iconRes, idx) ->
                                        NavigationBarItem(
                                            selected = currentTab == idx,
                                            onClick = { currentTab = idx },
                                            icon = {
                                                Icon(
                                                    painterResource(iconRes),
                                                    contentDescription = label,
                                                    modifier = Modifier.size(21.dp)
                                                )
                                            },
                                            label = {
                                                Text(
                                                    text = label,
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
                        Box(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(innerPadding)
                                .consumeWindowInsets(innerPadding)
                                .imePadding()
                        ) {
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
                                    onOpenQuiz = {
                                        practiceInitialMode = 1
                                        practiceNavNonce += 1
                                        currentTab = 2
                                    },
                                    onOpenSearch = {
                                        dictInitialQuery = ""
                                        dictInitialLesson = -1
                                        dictNavNonce += 1
                                        currentTab = 1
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
                                    navNonce = practiceNavNonce
                                )
                                3 -> CoursesScreen(
                                    state = state,
                                    onStudyLesson = { lesson ->
                                        vm.loadDueCards(lesson)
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
                                4 -> StatsSyncScreen(
                                    state = state,
                                    vm = vm,
                                    onPracticeLeeches = {
                                        vm.loadLeechCards()
                                        practiceInitialMode = 0
                                        practiceNavNonce += 1
                                        currentTab = 2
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
