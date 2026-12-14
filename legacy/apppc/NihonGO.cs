using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Text;
using System.Web.Script.Serialization;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Threading;

public class VocabItem
{
    public string id { get; set; }
    public int lesson { get; set; }
    public string lessonTitle { get; set; }
    public string kanji { get; set; }
    public string hiragana { get; set; }
    public string romaji { get; set; }
    public string hanviet { get; set; }
    public string meaning { get; set; }
    public string wordType { get; set; }
    public string level { get; set; }
    public string exampleJp { get; set; }
    public string exampleRomaji { get; set; }
    public string exampleVi { get; set; }
    public string note { get; set; }
}

public class VocabDisplayItem : INotifyPropertyChanged
{
    private static readonly SolidColorBrush BrushGold = CreateFrozenBrush(217, 119, 6);
    private static readonly SolidColorBrush BrushGray = CreateFrozenBrush(203, 213, 225);

    private static SolidColorBrush CreateFrozenBrush(byte r, byte g, byte b)
    {
        var br = new SolidColorBrush(Color.FromRgb(r, g, b));
        br.Freeze();
        return br;
    }

    public event PropertyChangedEventHandler PropertyChanged;

    private bool _isFavorite;
    private bool _isMastered;
    private bool _hasHanViet;

    public VocabItem Item { get; private set; }
    public string Id { get { return Item.id; } }
    public int Lesson { get { return Item.lesson; } }
    public string LessonBadge { get; private set; }
    public string Kanji { get; private set; }
    public string HiraganaBracket { get; private set; }
    public string HanVietBadge { get; private set; }
    public string MeaningText { get; private set; }

    // Precomputed normalized search fields (zero allocation during typing!)
    public string SearchKanji { get; private set; }
    public string SearchHira { get; private set; }
    public string SearchMeaningNorm { get; private set; }
    public string SearchHanVietNorm { get; private set; }
    public string[] SearchRomajiNorms { get; private set; }
    public string SearchLessonKey { get; private set; }

    public VocabDisplayItem(VocabItem item, string meaningNorm, string hvNorm, string[] romajiNorms)
    {
        Item = item;
        LessonBadge = "Bài " + item.lesson;
        Kanji = item.kanji ?? "";
        HiraganaBracket = "(" + (item.hiragana ?? "") + ")";
        _hasHanViet = !string.IsNullOrEmpty(item.hanviet);
        HanVietBadge = _hasHanViet ? ("[" + item.hanviet + "]") : "";
        MeaningText = "👉 " + (item.meaning ?? "");

        SearchKanji = item.kanji ?? "";
        SearchHira = item.hiragana ?? "";
        SearchMeaningNorm = meaningNorm;
        SearchHanVietNorm = hvNorm;
        SearchRomajiNorms = romajiNorms;
        SearchLessonKey = "bai " + item.lesson;
    }

    public bool IsFavorite
    {
        get { return _isFavorite; }
        set
        {
            if (_isFavorite != value)
            {
                _isFavorite = value;
                OnPropertyChanged("IsFavorite");
                OnPropertyChanged("StarSymbol");
                OnPropertyChanged("StarBrush");
            }
        }
    }

    public bool IsMastered
    {
        get { return _isMastered; }
        set
        {
            if (_isMastered != value)
            {
                _isMastered = value;
                OnPropertyChanged("IsMastered");
                OnPropertyChanged("MasteredVisibility");
            }
        }
    }

    public string StarSymbol { get { return _isFavorite ? "★" : "☆"; } }
    public Brush StarBrush { get { return _isFavorite ? BrushGold : BrushGray; } }
    public Visibility MasteredVisibility { get { return _isMastered ? Visibility.Visible : Visibility.Collapsed; } }
    public Visibility KanjiVisibility { get { return NihonGoApp.ShowKanji ? Visibility.Visible : Visibility.Collapsed; } }
    public Visibility FuriganaVisibility { get { return NihonGoApp.ShowFurigana ? Visibility.Visible : Visibility.Collapsed; } }
    public Visibility MeaningVisibility { get { return NihonGoApp.ShowMeaning ? Visibility.Visible : Visibility.Collapsed; } }
    public Visibility HanVietVisibility { get { return (_hasHanViet && NihonGoApp.ShowHanViet) ? Visibility.Visible : Visibility.Collapsed; } }
    public Visibility AllHiddenVisibility { get { return (!NihonGoApp.ShowKanji && !NihonGoApp.ShowFurigana && !NihonGoApp.ShowMeaning && !NihonGoApp.ShowHanViet) ? Visibility.Visible : Visibility.Collapsed; } }

    public void RefreshDisplayFlags()
    {
        OnPropertyChanged("KanjiVisibility");
        OnPropertyChanged("FuriganaVisibility");
        OnPropertyChanged("MeaningVisibility");
        OnPropertyChanged("HanVietVisibility");
        OnPropertyChanged("AllHiddenVisibility");
    }

    private void OnPropertyChanged(string name)
    {
        var handler = PropertyChanged;
        if (handler != null) handler(this, new PropertyChangedEventArgs(name));
    }
}

public class UserProgress
{
    public List<string> favorites { get; set; }
    public List<string> mastered { get; set; }
    public bool? showFurigana { get; set; }
    public bool? showKanji { get; set; }
    public bool? showMeaning { get; set; }
    public bool? showHanViet { get; set; }
    public int? flashcardDirection { get; set; }

    public UserProgress()
    {
        favorites = new List<string>();
        mastered = new List<string>();
    }
}

public class NihonGoApp
{
    public static bool ShowFurigana = true;
    public static bool ShowKanji = true;
    public static bool ShowMeaning = true;
    public static bool ShowHanViet = true;

    // Cached frozen brushes for zero allocation
    private static readonly SolidColorBrush BrushPrimary = Freeze(79, 70, 229);
    private static readonly SolidColorBrush BrushDarkText = Freeze(15, 23, 42);
    private static readonly SolidColorBrush BrushSlate = Freeze(71, 85, 105);
    private static readonly SolidColorBrush BrushMuted = Freeze(100, 116, 139);
    private static readonly SolidColorBrush BrushIndigoLight = Freeze(99, 102, 241);
    private static readonly SolidColorBrush BrushIndigoSoft = Freeze(238, 242, 255);
    private static readonly SolidColorBrush BrushSubtle = Freeze(241, 245, 249);
    private static readonly SolidColorBrush BrushAmber = Freeze(180, 83, 9);
    private static readonly SolidColorBrush BrushAmberBg = Freeze(254, 243, 199);
    private static readonly SolidColorBrush BrushAmberText = Freeze(217, 119, 6);
    private static readonly SolidColorBrush BrushGreen = Freeze(5, 150, 105);
    private static readonly SolidColorBrush BrushGreenDark = Freeze(4, 120, 87);
    private static readonly SolidColorBrush BrushGreenBg = Freeze(209, 250, 229);
    private static readonly SolidColorBrush BrushRed = Freeze(225, 29, 72);
    private static readonly SolidColorBrush BrushBorder = Freeze(226, 232, 240);
    private static readonly SolidColorBrush BrushChatText = Freeze(30, 41, 59);
    private static readonly SolidColorBrush BrushChatBg = Freeze(248, 250, 252);

    private static SolidColorBrush Freeze(byte r, byte g, byte b)
    {
        var br = new SolidColorBrush(Color.FromRgb(r, g, b));
        br.Freeze();
        return br;
    }

    private Window mainWindow;
    private List<VocabItem> allVocabs = new List<VocabItem>();
    private List<VocabDisplayItem> allDisplayVocabs = new List<VocabDisplayItem>();
    private Dictionary<string, VocabDisplayItem> displayById = new Dictionary<string, VocabDisplayItem>();

    private HashSet<string> favoriteIds = new HashSet<string>();
    private HashSet<string> masteredIds = new HashSet<string>();
    private int searchStatusFilter = 0; // 0 = All, 1 = Fav, 2 = Unlearned, 3 = Mastered
    private bool isSearchShuffled = false;
    private bool isFlashcardShuffled = false;
    private bool isUpdatingFlashcardFilters = false;
    private bool isHubDirty = true;

    private DispatcherTimer searchDebounceTimer;
    private readonly Random rng = new Random();

    // Header stats
    private TextBlock headerStatWords;
    private TextBlock headerStatLessons;
    private TextBlock headerStatFavs;
    private TextBlock headerStatMastered;

    // Top Navigation buttons & global display toggles
    private Button navBtnSearch;
    private Button navBtnAI;
    private Button navBtnFlashcard;
    private Button navBtnCourse;
    private Button btnToggleFurigana;
    private Button btnToggleKanji;
    private Button btnToggleMeaning;
    private Button btnToggleHanViet;
    private bool detailRevealOverride = false;
    private Border borderDetailHanViet;

    // Search Tab Controls
    private TextBox txtSearch;
    private TextBlock txtSearchPlaceholder;
    private ComboBox cbLessonFilter;
    private Button btnFilterAll;
    private Button btnFilterFav;
    private Button btnFilterUnlearned;
    private Button btnFilterMastered;
    private Button btnSearchShuffle;
    private Button btnSearchResetOrder;
    private Button btnSearchPracticeShuffle;
    private TextBlock txtResultCount;
    private ListBox lstVocabCards;
    private TextBlock txtEmptySearch;

    // Detail Inspector Controls
    private Border pnlDetailCard;
    private TextBlock txtDetailLesson;
    private TextBlock txtDetailLevel;
    private TextBlock txtDetailKanji;
    private TextBlock txtDetailHiragana;
    private TextBlock txtDetailRomaji;
    private TextBlock txtDetailHanViet;
    private TextBlock txtDetailWordType;
    private TextBlock txtDetailMeaning;
    private TextBlock txtDetailExJp;
    private TextBlock txtDetailExVi;
    private TextBlock txtDetailNote;
    private Border borderExSection;
    private Border borderNoteSection;
    private Button btnDetailFav;
    private Button btnDetailMastered;
    private Button btnDetailCopy;
    private Button btnDetailAskAi;

    // AI Tab Controls
    private StackPanel panelChatMessages;
    private ScrollViewer scrollChat;
    private TextBox txtAiInput;
    private Button btnAiSend;

    // Flashcard Tab Controls
    private ComboBox cbFlashcardLesson;
    private ComboBox cbFlashcardFilter;
    private Button btnCardShuffle;
    private Button btnDirJpToVi;
    private Button btnDirViToJp;
    private TextBlock txtCardShuffleStatus;
    private TextBlock txtCardCounter;
    private ProgressBar pbCardMastery;
    private TextBlock txtCardMasteryPercent;
    private Border cardContainer;
    private TextBlock txtCardLesson;
    private TextBlock txtCardHint;
    private TextBlock txtCardMainText;
    private TextBlock txtCardSubText;
    private TextBlock txtCardExtraText;
    private Button btnCardPrev;
    private Button btnCardFlip;
    private Button btnCardNext;
    private Button btnCardKnown;
    private Button btnCardReview;
    private Button btnCardFav;
    private List<VocabDisplayItem> flashcardList = new List<VocabDisplayItem>();
    private int flashcardIndex = 0;
    private int flashcardDirection = 0; // 0 = Nhật -> Việt, 1 = Việt -> Nhật
    private bool isCardFlipped = false;

    // Course Hub Controls
    private TextBlock txtHubMasteredSummary;
    private ProgressBar pbHubOverall;
    private TextBlock txtHubTotalWords;
    private TextBlock txtHubTotalLessons;
    private TextBlock txtHubMasteredWords;
    private TextBlock txtHubUnlearnedWords;
    private TextBlock txtHubFavWords;
    private WrapPanel panelLessonCards;

    private TabControl mainTabs;
    private VocabDisplayItem selectedDisplay = null;

    [STAThread]
    public static void Main()
    {
        var app = new Application();
        var nihongo = new NihonGoApp();
        nihongo.Run(app);
    }

    public void Run(Application app)
    {
        string xaml = BuildXaml();
        mainWindow = (Window)XamlReader.Parse(xaml);

        BindControls();
        LoadUserProgress();
        LoadData();

        mainWindow.KeyDown += OnWindowKeyDown;

        app.Run(mainWindow);
    }

    private string BuildXaml()
    {
        return @"<Window xmlns=""http://schemas.microsoft.com/winfx/2006/xaml/presentation""
        xmlns:x=""http://schemas.microsoft.com/winfx/2006/xaml""
        Title=""NihonGO Studio - Học &amp; Tra Cứu Từ Vựng Tiếng Nhật N3""
        Width=""1260"" Height=""830"" MinWidth=""1100"" MinHeight=""700""
        WindowStartupLocation=""CenterScreen""
        Background=""#F4F6FB""
        FontFamily=""Segoe UI, Meiryo, 'Yu Gothic', sans-serif"">

    <Window.Resources>
        <Style TargetType=""Button"">
            <Setter Property=""Cursor"" Value=""Hand""/>
            <Setter Property=""FontWeight"" Value=""SemiBold""/>
        </Style>

        <!-- Clean lightweight card item style for virtualized ListBox -->
        <Style x:Key=""VocabCardItemStyle"" TargetType=""ListBoxItem"">
            <Setter Property=""HorizontalContentAlignment"" Value=""Stretch""/>
            <Setter Property=""Padding"" Value=""0""/>
            <Setter Property=""Margin"" Value=""0,0,0,7""/>
            <Setter Property=""FocusVisualStyle"" Value=""{x:Null}""/>
            <Setter Property=""Template"">
                <Setter.Value>
                    <ControlTemplate TargetType=""ListBoxItem"">
                        <Border x:Name=""Bd"" Background=""White"" CornerRadius=""11"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Padding=""13,10"" Cursor=""Hand"">
                            <ContentPresenter/>
                        </Border>
                        <ControlTemplate.Triggers>
                            <Trigger Property=""IsMouseOver"" Value=""True"">
                                <Setter TargetName=""Bd"" Property=""BorderBrush"" Value=""#A5B4FC""/>
                            </Trigger>
                            <Trigger Property=""IsSelected"" Value=""True"">
                                <Setter TargetName=""Bd"" Property=""Background"" Value=""#EEF2FF""/>
                                <Setter TargetName=""Bd"" Property=""BorderBrush"" Value=""#6366F1""/>
                            </Trigger>
                        </ControlTemplate.Triggers>
                    </ControlTemplate>
                </Setter.Value>
            </Setter>
        </Style>
    </Window.Resources>

    <Grid>
        <Grid.RowDefinitions>
            <RowDefinition Height=""72""/>
            <RowDefinition Height=""54""/>
            <RowDefinition Height=""*""/>
        </Grid.RowDefinitions>

        <!-- TOP APP HEADER WITH AIZOME INDIGO GRADIENT -->
        <Border Grid.Row=""0"">
            <Border.Background>
                <LinearGradientBrush StartPoint=""0,0"" EndPoint=""1,1"">
                    <GradientStop Color=""#3730A3"" Offset=""0.0""/>
                    <GradientStop Color=""#4F46E5"" Offset=""0.55""/>
                    <GradientStop Color=""#6366F1"" Offset=""1.0""/>
                </LinearGradientBrush>
            </Border.Background>
            <Grid Margin=""22,0,22,0"">
                <Grid.ColumnDefinitions>
                    <ColumnDefinition Width=""*""/>
                    <ColumnDefinition Width=""Auto""/>
                </Grid.ColumnDefinitions>

                <!-- Left: Emblem Logo & Branding -->
                <StackPanel Orientation=""Horizontal"" VerticalAlignment=""Center"">
                    <Grid Width=""44"" Height=""44"" Margin=""0,0,14,0"">
                        <Border Width=""44"" Height=""44"" CornerRadius=""14"" Background=""#312E81"" BorderBrush=""#818CF8"" BorderThickness=""1.5"">
                            <TextBlock Text=""語"" Foreground=""White"" FontSize=""23"" FontWeight=""ExtraBold"" HorizontalAlignment=""Center"" VerticalAlignment=""Center""/>
                        </Border>
                        <Ellipse Width=""8"" Height=""8"" Fill=""#FB7185"" HorizontalAlignment=""Right"" VerticalAlignment=""Top"" Margin=""0,2,2,0""/>
                    </Grid>
                    <StackPanel VerticalAlignment=""Center"">
                        <StackPanel Orientation=""Horizontal"">
                            <TextBlock Text=""NihonGO Studio"" Foreground=""White"" FontSize=""20"" FontWeight=""Bold""/>
                            <Border Background=""#312E81"" CornerRadius=""6"" Padding=""8,2"" Margin=""10,0,0,0"" VerticalAlignment=""Center"">
                                <TextBlock Text=""DESKTOP v2.0"" Foreground=""#C7D2FE"" FontSize=""9.5"" FontWeight=""Bold""/>
                            </Border>
                        </StackPanel>
                        <TextBlock Text=""Học &amp; Tra Cứu Từ Vựng N3 Soumatome • Trợ Lý AI • Flashcard Thông Minh"" Foreground=""#E0E7FF"" FontSize=""11.5"" Margin=""0,2,0,0""/>
                    </StackPanel>
                </StackPanel>

                <!-- Right: Live Statistics Pills -->
                <StackPanel Grid.Column=""1"" Orientation=""Horizontal"" VerticalAlignment=""Center"">
                    <Border Background=""#312E81"" CornerRadius=""10"" Padding=""12,6"" Margin=""0,0,8,0"">
                        <StackPanel Orientation=""Horizontal"">
                            <TextBlock Text=""📚 "" FontSize=""11""/>
                            <TextBlock x:Name=""headerStatWords"" Text=""601 từ"" Foreground=""White"" FontWeight=""Bold"" FontSize=""11.5""/>
                        </StackPanel>
                    </Border>
                    <Border Background=""#312E81"" CornerRadius=""10"" Padding=""12,6"" Margin=""0,0,8,0"">
                        <StackPanel Orientation=""Horizontal"">
                            <TextBlock Text=""📖 "" FontSize=""11""/>
                            <TextBlock x:Name=""headerStatLessons"" Text=""14 bài"" Foreground=""#A5B4FC"" FontWeight=""Bold"" FontSize=""11.5""/>
                        </StackPanel>
                    </Border>
                    <Border Background=""#312E81"" CornerRadius=""10"" Padding=""12,6"" Margin=""0,0,8,0"">
                        <StackPanel Orientation=""Horizontal"">
                            <TextBlock Text=""⭐ "" FontSize=""11""/>
                            <TextBlock x:Name=""headerStatFavs"" Text=""0 sao"" Foreground=""#FDE047"" FontWeight=""Bold"" FontSize=""11.5""/>
                        </StackPanel>
                    </Border>
                    <Border Background=""#065F46"" CornerRadius=""10"" Padding=""12,6"" Margin=""0,0,8,0"">
                        <StackPanel Orientation=""Horizontal"">
                            <TextBlock Text=""✓ Đã thuộc: "" Foreground=""#A7F3D0"" FontSize=""11""/>
                            <TextBlock x:Name=""headerStatMastered"" Text=""0/601 (0%)"" Foreground=""White"" FontWeight=""Bold"" FontSize=""11.5""/>
                        </StackPanel>
                    </Border>
                    <Border Background=""#1E1B4B"" CornerRadius=""10"" Padding=""10,6"">
                        <StackPanel Orientation=""Horizontal"">
                            <Ellipse Width=""7"" Height=""7"" Fill=""#34D399"" Margin=""0,0,6,0"" VerticalAlignment=""Center""/>
                            <TextBlock Text=""Offline Sẵn Sàng"" Foreground=""#A7F3D0"" FontSize=""11"" FontWeight=""Bold""/>
                        </StackPanel>
                    </Border>
                </StackPanel>
            </Grid>
        </Border>

        <!-- NAVIGATION TABS BAR + DISPLAY TOGGLES -->
        <Border Grid.Row=""1"" Background=""White"" BorderBrush=""#E2E8F0"" BorderThickness=""0,0,0,1"">
            <Grid Margin=""22,0,22,0"">
                <StackPanel Orientation=""Horizontal"">
                    <Button x:Name=""navBtnSearch"" Content=""🔍  Tra Cứu Từ Vựng"" Height=""40"" Padding=""18,0"" Margin=""0,6,8,0"" Background=""#4F46E5"" Foreground=""White"" FontSize=""12.5"" FontWeight=""Bold"" BorderThickness=""0"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""10""/></Style></Button.Resources>
                    </Button>
                    <Button x:Name=""navBtnAI"" Content=""🤖  Trợ Lý AI Thông Minh"" Height=""40"" Padding=""18,0"" Margin=""0,6,8,0"" Background=""Transparent"" Foreground=""#475569"" FontSize=""12.5"" FontWeight=""SemiBold"" BorderThickness=""0"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""10""/></Style></Button.Resources>
                    </Button>
                    <Button x:Name=""navBtnFlashcard"" Content=""🗂️  Flashcard Ôn Tập"" Height=""40"" Padding=""18,0"" Margin=""0,6,8,0"" Background=""Transparent"" Foreground=""#475569"" FontSize=""12.5"" FontWeight=""SemiBold"" BorderThickness=""0"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""10""/></Style></Button.Resources>
                    </Button>
                    <Button x:Name=""navBtnCourse"" Content=""📊  Khóa Học &amp; Tiến Độ"" Height=""40"" Padding=""18,0"" Margin=""0,6,0,0"" Background=""Transparent"" Foreground=""#475569"" FontSize=""12.5"" FontWeight=""SemiBold"" BorderThickness=""0"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""10""/></Style></Button.Resources>
                    </Button>
                </StackPanel>

                <!-- Global Visibility Toggles: Furigana / Kanji / Meaning / HanViet -->
                <StackPanel Orientation=""Horizontal"" HorizontalAlignment=""Right"" VerticalAlignment=""Center"">
                    <TextBlock Text=""Hiển thị:"" Foreground=""#64748B"" FontSize=""11.5"" FontWeight=""SemiBold"" VerticalAlignment=""Center"" Margin=""0,0,8,0""/>
                    <Button x:Name=""btnToggleFurigana"" Content=""✓ Furigana"" Height=""30"" Padding=""10,0"" Margin=""0,0,5,0"" Background=""#EEF2FF"" Foreground=""#4338CA"" FontSize=""11.5"" FontWeight=""Bold"" BorderThickness=""1"" BorderBrush=""#C7D2FE"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""15""/></Style></Button.Resources>
                    </Button>
                    <Button x:Name=""btnToggleKanji"" Content=""✓ Kanji"" Height=""30"" Padding=""10,0"" Margin=""0,0,5,0"" Background=""#EEF2FF"" Foreground=""#4338CA"" FontSize=""11.5"" FontWeight=""Bold"" BorderThickness=""1"" BorderBrush=""#C7D2FE"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""15""/></Style></Button.Resources>
                    </Button>
                    <Button x:Name=""btnToggleMeaning"" Content=""✓ Nghĩa"" Height=""30"" Padding=""10,0"" Margin=""0,0,5,0"" Background=""#EEF2FF"" Foreground=""#4338CA"" FontSize=""11.5"" FontWeight=""Bold"" BorderThickness=""1"" BorderBrush=""#C7D2FE"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""15""/></Style></Button.Resources>
                    </Button>
                    <Button x:Name=""btnToggleHanViet"" Content=""✓ Hán Việt"" Height=""30"" Padding=""10,0"" Background=""#EEF2FF"" Foreground=""#4338CA"" FontSize=""11.5"" FontWeight=""Bold"" BorderThickness=""1"" BorderBrush=""#C7D2FE"">
                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""15""/></Style></Button.Resources>
                    </Button>
                </StackPanel>
            </Grid>
        </Border>

        <!-- MAIN CONTENT AREA -->
        <TabControl x:Name=""mainTabs"" Grid.Row=""2"" BorderThickness=""0"" Background=""Transparent"">
            <TabControl.ItemContainerStyle>
                <Style TargetType=""TabItem""><Setter Property=""Visibility"" Value=""Collapsed""/></Style>
            </TabControl.ItemContainerStyle>

            <!-- TAB 0: TRA CỨU TỪ VỰNG (VIRTUALIZED 60FPS) -->
            <TabItem>
                <Grid Margin=""22,14,22,18"">
                    <Grid.RowDefinitions>
                        <RowDefinition Height=""Auto""/>
                        <RowDefinition Height=""*""/>
                    </Grid.RowDefinitions>

                    <!-- Filter Bar -->
                    <Border Grid.Row=""0"" Background=""White"" CornerRadius=""14"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Margin=""0,0,0,12"" Padding=""12,10"">
                        <Grid>
                            <Grid.RowDefinitions>
                                <RowDefinition Height=""Auto""/>
                                <RowDefinition Height=""Auto""/>
                            </Grid.RowDefinitions>

                            <!-- Search input & Lesson filter -->
                            <Grid Grid.Row=""0"">
                                <Grid.ColumnDefinitions>
                                    <ColumnDefinition Width=""*""/>
                                    <ColumnDefinition Width=""260""/>
                                    <ColumnDefinition Width=""Auto""/>
                                </Grid.ColumnDefinitions>

                                <Border Grid.Column=""0"" Background=""#F8FAFC"" CornerRadius=""10"" BorderBrush=""#CBD5E1"" BorderThickness=""1"" Margin=""0,0,10,0"">
                                    <Grid>
                                        <TextBlock x:Name=""txtSearchPlaceholder"" Text=""🔍 Nhập Romaji (vd: kyoshi, shushou), Kanji (教師), Hiragana, hoặc nghĩa tiếng Việt..."" Foreground=""#94A3B8"" FontSize=""12.5"" Margin=""12,8,0,0"" IsHitTestVisible=""False""/>
                                        <TextBox x:Name=""txtSearch"" Background=""Transparent"" BorderThickness=""0"" FontSize=""13"" FontWeight=""Medium"" Padding=""10,7"" VerticalAlignment=""Center""/>
                                    </Grid>
                                </Border>

                                <ComboBox x:Name=""cbLessonFilter"" Grid.Column=""1"" Height=""38"" FontSize=""12.5"" FontWeight=""Medium"" VerticalContentAlignment=""Center"" Margin=""0,0,10,0""/>

                                <Border Grid.Column=""2"" Background=""#EEF2FF"" CornerRadius=""10"" Padding=""14,8"" BorderBrush=""#C7D2FE"" BorderThickness=""1"">
                                    <TextBlock x:Name=""txtResultCount"" Text=""601 từ tìm thấy"" Foreground=""#4338CA"" FontWeight=""Bold"" FontSize=""12""/>
                                </Border>
                            </Grid>

                            <!-- Quick Status Filter Pills & Lesson Shuffle Actions -->
                            <Grid Grid.Row=""1"" Margin=""0,8,0,0"">
                                <StackPanel Orientation=""Horizontal"" VerticalAlignment=""Center"">
                                    <TextBlock Text=""Lọc trạng thái: "" Foreground=""#64748B"" FontSize=""11.5"" FontWeight=""SemiBold"" VerticalAlignment=""Center"" Margin=""0,0,8,0""/>
                                    <Button x:Name=""btnFilterAll"" Content=""Tất cả"" Height=""28"" Padding=""12,0"" Margin=""0,0,6,0"" Background=""#4F46E5"" Foreground=""White"" FontSize=""11.5"" BorderThickness=""0"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                    <Button x:Name=""btnFilterFav"" Content=""⭐ Yêu thích"" Height=""28"" Padding=""12,0"" Margin=""0,0,6,0"" Background=""#F1F5F9"" Foreground=""#475569"" FontSize=""11.5"" BorderThickness=""0"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                    <Button x:Name=""btnFilterUnlearned"" Content=""○ Chưa thuộc"" Height=""28"" Padding=""12,0"" Margin=""0,0,6,0"" Background=""#F1F5F9"" Foreground=""#475569"" FontSize=""11.5"" BorderThickness=""0"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                    <Button x:Name=""btnFilterMastered"" Content=""✓ Đã thuộc"" Height=""28"" Padding=""12,0"" Margin=""0,0,6,0"" Background=""#F1F5F9"" Foreground=""#475569"" FontSize=""11.5"" BorderThickness=""0"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                </StackPanel>

                                <StackPanel Orientation=""Horizontal"" HorizontalAlignment=""Right"" VerticalAlignment=""Center"">
                                    <Button x:Name=""btnSearchResetOrder"" Content=""↺ Thứ tự gốc"" Height=""28"" Padding=""10,0"" Margin=""0,0,6,0"" Background=""#F1F5F9"" Foreground=""#475569"" FontSize=""11.5"" BorderThickness=""0"" Visibility=""Collapsed"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                    <Button x:Name=""btnSearchShuffle"" Content=""🔀 Trộn danh sách"" Height=""28"" Padding=""12,0"" Margin=""0,0,6,0"" Background=""#F1F5F9"" Foreground=""#334155"" FontSize=""11.5"" BorderThickness=""0"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                    <Button x:Name=""btnSearchPracticeShuffle"" Content=""🗂️ Trộn thẻ ôn bài này"" Height=""28"" Padding=""12,0"" Background=""#EEF2FF"" Foreground=""#4338CA"" FontSize=""11.5"" FontWeight=""Bold"" BorderThickness=""1"" BorderBrush=""#C7D2FE"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                </StackPanel>
                            </Grid>
                        </Grid>
                    </Border>

                    <!-- Split Virtualized List / Detail -->
                    <Grid Grid.Row=""1"">
                        <Grid.ColumnDefinitions>
                            <ColumnDefinition Width=""52*""/>
                            <ColumnDefinition Width=""12""/>
                            <ColumnDefinition Width=""48*""/>
                        </Grid.ColumnDefinitions>

                        <!-- Left: High-Performance Virtualized ListBox -->
                        <Border Grid.Column=""0"" Background=""White"" CornerRadius=""16"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Padding=""8"">
                            <Grid>
                                <TextBlock x:Name=""txtEmptySearch"" Text=""🔍 Không tìm thấy từ vựng phù hợp. Thử đổi từ khóa hoặc chọn 'Tất cả'."" Foreground=""#94A3B8"" FontSize=""13"" FontWeight=""SemiBold"" HorizontalAlignment=""Center"" VerticalAlignment=""Center"" Visibility=""Collapsed""/>
                                <ListBox x:Name=""lstVocabCards"" Background=""Transparent"" BorderThickness=""0""
                                         ItemContainerStyle=""{StaticResource VocabCardItemStyle}""
                                         VirtualizingStackPanel.IsVirtualizing=""True""
                                         VirtualizingStackPanel.VirtualizationMode=""Recycling""
                                         ScrollViewer.VerticalScrollBarVisibility=""Auto""
                                         ScrollViewer.HorizontalScrollBarVisibility=""Disabled""
                                         ScrollViewer.CanContentScroll=""True"">
                                    <ListBox.ItemTemplate>
                                        <DataTemplate>
                                            <Grid>
                                                <Grid.RowDefinitions>
                                                    <RowDefinition Height=""Auto""/>
                                                    <RowDefinition Height=""Auto""/>
                                                    <RowDefinition Height=""Auto""/>
                                                </Grid.RowDefinitions>

                                                <Grid Grid.Row=""0"" Margin=""0,0,0,4"">
                                                    <Grid.ColumnDefinitions>
                                                        <ColumnDefinition Width=""*""/>
                                                        <ColumnDefinition Width=""Auto""/>
                                                    </Grid.ColumnDefinitions>
                                                    <StackPanel Grid.Column=""0"" Orientation=""Horizontal"">
                                                        <Border Background=""#EEF2FF"" CornerRadius=""6"" Padding=""6,2"" Margin=""0,0,6,0"">
                                                            <TextBlock Text=""{Binding LessonBadge}"" Foreground=""#4F46E5"" FontSize=""10.5"" FontWeight=""Bold""/>
                                                        </Border>
                                                        <Border Background=""#ECFDF5"" CornerRadius=""6"" Padding=""6,2"" Margin=""0,0,6,0"" Visibility=""{Binding MasteredVisibility}"">
                                                            <TextBlock Text=""✓ Đã thuộc"" Foreground=""#059669"" FontSize=""10"" FontWeight=""Bold""/>
                                                        </Border>
                                                        <TextBlock Text=""{Binding HanVietBadge}"" Foreground=""#D97706"" FontSize=""10.5"" FontWeight=""Bold"" VerticalAlignment=""Center"" Visibility=""{Binding HanVietVisibility}""/>
                                                    </StackPanel>
                                                    <Button x:Name=""btnRowStar"" Grid.Column=""1"" Content=""{Binding StarSymbol}"" Foreground=""{Binding StarBrush}"" Background=""Transparent"" BorderThickness=""0"" FontSize=""15"" Padding=""4,0"" Focusable=""False"" Tag=""{Binding}""/>
                                                </Grid>

                                                <StackPanel Grid.Row=""1"" Orientation=""Horizontal"" Margin=""0,0,0,3"">
                                                    <TextBlock Text=""{Binding Kanji}"" Foreground=""#0F172A"" FontSize=""17.5"" FontWeight=""Bold"" Margin=""0,0,8,0"" Visibility=""{Binding KanjiVisibility}""/>
                                                    <TextBlock Text=""{Binding HiraganaBracket}"" Foreground=""#6366F1"" FontSize=""13"" FontWeight=""SemiBold"" VerticalAlignment=""Bottom"" Margin=""0,0,0,1"" Visibility=""{Binding FuriganaVisibility}""/>
                                                </StackPanel>

                                                <TextBlock Grid.Row=""2"" Text=""{Binding MeaningText}"" Foreground=""#334155"" FontSize=""12.5"" FontWeight=""Medium"" TextTrimming=""CharacterEllipsis"" Visibility=""{Binding MeaningVisibility}""/>
                                                <TextBlock Grid.Row=""2"" Text=""••• Đang ẩn (bật Furigana / Kanji / Nghĩa / Hán Việt ở trên)"" Foreground=""#94A3B8"" FontSize=""11.5"" FontStyle=""Italic"" Visibility=""{Binding AllHiddenVisibility}""/>
                                            </Grid>
                                        </DataTemplate>
                                    </ListBox.ItemTemplate>
                                </ListBox>
                            </Grid>
                        </Border>

                        <!-- Right: Detailed Vocab Inspector Card -->
                        <Border x:Name=""pnlDetailCard"" Grid.Column=""2"" Background=""White"" CornerRadius=""18"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Padding=""22"">
                            <ScrollViewer VerticalScrollBarVisibility=""Auto"">
                                <StackPanel>
                                    <!-- Badges Header -->
                                    <StackPanel Orientation=""Horizontal"" Margin=""0,0,0,12"">
                                        <Border Background=""#EEF2FF"" CornerRadius=""8"" Padding=""10,4"" Margin=""0,0,6,0"">
                                            <TextBlock x:Name=""txtDetailLesson"" Text=""Bài 18"" Foreground=""#4F46E5"" FontWeight=""Bold"" FontSize=""11.5""/>
                                        </Border>
                                        <Border Background=""#ECFDF5"" CornerRadius=""8"" Padding=""10,4"" Margin=""0,0,6,0"">
                                            <TextBlock x:Name=""txtDetailLevel"" Text=""N3"" Foreground=""#059669"" FontWeight=""Bold"" FontSize=""11.5""/>
                                        </Border>
                                        <Border Background=""#F1F5F9"" CornerRadius=""8"" Padding=""8,4"" Margin=""0,0,6,0"">
                                            <TextBlock x:Name=""txtDetailWordType"" Text=""Danh từ"" Foreground=""#475569"" FontWeight=""SemiBold"" FontSize=""11""/>
                                        </Border>
                                        <Border x:Name=""borderDetailHanViet"" Background=""#FEF3C7"" CornerRadius=""8"" Padding=""10,4"">
                                            <TextBlock x:Name=""txtDetailHanViet"" Text=""[TUYỂN CỬ]"" Foreground=""#D97706"" FontWeight=""Bold"" FontSize=""11.5""/>
                                        </Border>
                                    </StackPanel>

                                    <!-- Main Kanji & Reading -->
                                    <TextBlock x:Name=""txtDetailHiragana"" Text=""せんきょ"" Foreground=""#6366F1"" FontSize=""16"" FontWeight=""SemiBold""/>
                                    <TextBlock x:Name=""txtDetailKanji"" Text=""選挙"" Foreground=""#0F172A"" FontSize=""36"" FontWeight=""Bold"" Margin=""0,2,0,0""/>
                                    <TextBlock x:Name=""txtDetailRomaji"" Text=""senkyo"" Foreground=""#94A3B8"" FontSize=""13"" FontStyle=""Italic"" Margin=""0,2,0,12""/>

                                    <!-- Quick Action Buttons -->
                                    <StackPanel Orientation=""Horizontal"" Margin=""0,0,0,14"">
                                        <Button x:Name=""btnDetailFav"" Content=""⭐ Yêu thích"" Height=""34"" Padding=""12,0"" Margin=""0,0,8,0"" Background=""#FEF3C7"" Foreground=""#B45309"" FontSize=""12"" BorderThickness=""0"">
                                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""8""/></Style></Button.Resources>
                                        </Button>
                                        <Button x:Name=""btnDetailMastered"" Content=""✓ Đánh dấu đã thuộc"" Height=""34"" Padding=""12,0"" Margin=""0,0,8,0"" Background=""#ECFDF5"" Foreground=""#047857"" FontSize=""12"" BorderThickness=""0"">
                                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""8""/></Style></Button.Resources>
                                        </Button>
                                        <Button x:Name=""btnDetailCopy"" Content=""📋 Sao chép"" Height=""34"" Padding=""12,0"" Margin=""0,0,8,0"" Background=""#F1F5F9"" Foreground=""#334155"" FontSize=""12"" BorderThickness=""0"">
                                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""8""/></Style></Button.Resources>
                                        </Button>
                                        <Button x:Name=""btnDetailAskAi"" Content=""🤖 Hỏi AI"" Height=""34"" Padding=""14,0"" Background=""#4F46E5"" Foreground=""White"" FontSize=""12"" FontWeight=""Bold"" BorderThickness=""0"">
                                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""8""/></Style></Button.Resources>
                                        </Button>
                                    </StackPanel>

                                    <!-- Meaning Box -->
                                    <Border Background=""#F8FAFC"" CornerRadius=""12"" Padding=""14,10"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Margin=""0,0,0,12"">
                                        <TextBlock x:Name=""txtDetailMeaning"" Text=""👉 Cuộc bầu cử, tuyển cử"" Foreground=""#1E293B"" FontSize=""14.5"" FontWeight=""Bold"" TextWrapping=""Wrap""/>
                                    </Border>

                                    <!-- Example Box -->
                                    <Border x:Name=""borderExSection"" Background=""#F1F5F9"" CornerRadius=""12"" Padding=""14,10"" Margin=""0,0,0,12"">
                                        <StackPanel>
                                            <TextBlock Text=""📖 Câu ví dụ minh họa:"" Foreground=""#475569"" FontSize=""11"" FontWeight=""Bold"" Margin=""0,0,0,6""/>
                                            <TextBlock x:Name=""txtDetailExJp"" Text=""今週末は、市長選挙ですね。"" Foreground=""#0F172A"" FontSize=""13.5"" FontWeight=""SemiBold"" TextWrapping=""Wrap""/>
                                            <TextBlock x:Name=""txtDetailExVi"" Text=""Cuối tuần này là bầu cử Thị trưởng nhỉ."" Foreground=""#64748B"" FontSize=""12.5"" FontStyle=""Italic"" Margin=""0,4,0,0"" TextWrapping=""Wrap""/>
                                        </StackPanel>
                                    </Border>

                                    <!-- Note Box -->
                                    <Border x:Name=""borderNoteSection"" Background=""#FFFBEB"" CornerRadius=""12"" Padding=""14,10"" BorderBrush=""#FDE68A"" BorderThickness=""1"">
                                        <StackPanel>
                                            <TextBlock Text=""💡 Điểm lưu ý / Phân biệt quan trọng:"" Foreground=""#B45309"" FontSize=""11"" FontWeight=""Bold"" Margin=""0,0,0,4""/>
                                            <TextBlock x:Name=""txtDetailNote"" Text=""Các cụm từ hay gặp..."" Foreground=""#92400E"" FontSize=""12"" TextWrapping=""Wrap""/>
                                        </StackPanel>
                                    </Border>
                                </StackPanel>
                            </ScrollViewer>
                        </Border>
                    </Grid>
                </Grid>
            </TabItem>

            <!-- TAB 1: AI TRỢ LÝ HỎI ĐÁP -->
            <TabItem>
                <Grid Margin=""22,14,22,18"">
                    <Grid.RowDefinitions>
                        <RowDefinition Height=""Auto""/>
                        <RowDefinition Height=""*""/>
                        <RowDefinition Height=""60""/>
                    </Grid.RowDefinitions>

                    <!-- Prompt Suggestion Chips -->
                    <Border Grid.Row=""0"" Background=""#EEF2FF"" CornerRadius=""14"" Padding=""14,10"" Margin=""0,0,0,12"" BorderBrush=""#C7D2FE"" BorderThickness=""1"">
                        <StackPanel>
                            <TextBlock Text=""⚡ BẤM ĐỂ HỎI NHANH TRỢ LÝ AI (TRA CỨU &amp; PHÂN BIỆT TỪ VỰNG):"" Foreground=""#4338CA"" FontSize=""10.5"" FontWeight=""Bold"" Margin=""0,0,0,8""/>
                            <WrapPanel x:Name=""panelPromptChips""/>
                        </StackPanel>
                    </Border>

                    <!-- Chat Box -->
                    <Border Grid.Row=""1"" Background=""White"" CornerRadius=""16"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Padding=""14"">
                        <ScrollViewer x:Name=""scrollChat"" VerticalScrollBarVisibility=""Auto"">
                            <StackPanel x:Name=""panelChatMessages""/>
                        </ScrollViewer>
                    </Border>

                    <!-- Input Form -->
                    <Grid Grid.Row=""2"" Margin=""0,10,0,0"">
                        <Grid.ColumnDefinitions>
                            <ColumnDefinition Width=""*""/>
                            <ColumnDefinition Width=""130""/>
                        </Grid.ColumnDefinitions>

                        <Border Grid.Column=""0"" Background=""White"" CornerRadius=""12"" BorderBrush=""#CBD5E1"" BorderThickness=""1"" Margin=""0,0,10,0"">
                            <TextBox x:Name=""txtAiInput"" Background=""Transparent"" BorderThickness=""0"" FontSize=""13"" Padding=""12,10"" VerticalAlignment=""Center""/>
                        </Border>

                        <Button x:Name=""btnAiSend"" Grid.Column=""1"" Content=""Gửi Hỏi AI"" Background=""#4F46E5"" Foreground=""White"" FontSize=""13"" FontWeight=""Bold"" BorderThickness=""0"">
                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""12""/></Style></Button.Resources>
                        </Button>
                    </Grid>
                </Grid>
            </TabItem>

            <!-- TAB 2: FLASHCARD ÔN TẬP (NO DROPSHADOW LAG) -->
            <TabItem>
                <Grid Margin=""22,14,22,18"">
                    <Grid.RowDefinitions>
                        <RowDefinition Height=""Auto""/>
                        <RowDefinition Height=""*""/>
                        <RowDefinition Height=""70""/>
                    </Grid.RowDefinitions>

                    <Border Grid.Row=""0"" Background=""White"" CornerRadius=""14"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Margin=""0,0,0,14"" Padding=""16,10"">
                        <Grid>
                            <Grid.RowDefinitions>
                                <RowDefinition Height=""Auto""/>
                                <RowDefinition Height=""Auto""/>
                            </Grid.RowDefinitions>

                            <Grid Grid.Row=""0"">
                                <Grid.ColumnDefinitions>
                                    <ColumnDefinition Width=""Auto""/>
                                    <ColumnDefinition Width=""Auto""/>
                                    <ColumnDefinition Width=""Auto""/>
                                    <ColumnDefinition Width=""*""/>
                                    <ColumnDefinition Width=""Auto""/>
                                </Grid.ColumnDefinitions>

                                <StackPanel Grid.Column=""0"" Orientation=""Horizontal"" VerticalAlignment=""Center"" Margin=""0,0,14,0"">
                                    <TextBlock Text=""Bài học: "" Foreground=""#475569"" FontWeight=""SemiBold"" FontSize=""12.5"" VerticalAlignment=""Center"" Margin=""0,0,6,0""/>
                                    <ComboBox x:Name=""cbFlashcardLesson"" Width=""190"" Height=""34"" FontSize=""12"" FontWeight=""Medium"" VerticalContentAlignment=""Center""/>
                                </StackPanel>

                                <StackPanel Grid.Column=""1"" Orientation=""Horizontal"" VerticalAlignment=""Center"" Margin=""0,0,14,0"">
                                    <TextBlock Text=""Chế độ: "" Foreground=""#475569"" FontWeight=""SemiBold"" FontSize=""12.5"" VerticalAlignment=""Center"" Margin=""0,0,6,0""/>
                                    <ComboBox x:Name=""cbFlashcardFilter"" Width=""150"" Height=""34"" FontSize=""12"" FontWeight=""Medium"" VerticalContentAlignment=""Center"">
                                        <ComboBoxItem Content=""Tất cả từ vựng"" IsSelected=""True""/>
                                        <ComboBoxItem Content=""Chỉ từ chưa thuộc""/>
                                        <ComboBoxItem Content=""Chỉ từ yêu thích ⭐""/>
                                    </ComboBox>
                                </StackPanel>

                                <Button x:Name=""btnCardShuffle"" Grid.Column=""2"" Content=""🔀 Trộn thẻ trong bài"" Height=""34"" Padding=""12,0"" Background=""#4F46E5"" Foreground=""White"" FontSize=""12"" FontWeight=""Bold"" BorderThickness=""0"">
                                    <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""8""/></Style></Button.Resources>
                                </Button>

                                <StackPanel Grid.Column=""3"" Orientation=""Horizontal"" HorizontalAlignment=""Right"" VerticalAlignment=""Center"" Margin=""0,0,14,0"">
                                    <Border Background=""#F8FAFC"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" CornerRadius=""8"" Padding=""8,4"" Margin=""0,0,10,0"">
                                        <TextBlock x:Name=""txtCardShuffleStatus"" Text=""📖 Thứ tự giáo trình"" Foreground=""#64748B"" FontSize=""11"" FontWeight=""Bold""/>
                                    </Border>
                                    <TextBlock Text=""Đã thuộc: "" Foreground=""#64748B"" FontSize=""11.5"" FontWeight=""SemiBold"" VerticalAlignment=""Center"" Margin=""0,0,6,0""/>
                                    <ProgressBar x:Name=""pbCardMastery"" Width=""100"" Height=""8"" Background=""#E2E8F0"" Foreground=""#10B981"" BorderThickness=""0"" VerticalAlignment=""Center"" Margin=""0,0,8,0""/>
                                    <TextBlock x:Name=""txtCardMasteryPercent"" Text=""0%"" Foreground=""#059669"" FontWeight=""Bold"" FontSize=""11.5"" VerticalAlignment=""Center""/>
                                </StackPanel>

                                <Border Grid.Column=""4"" Background=""#EEF2FF"" CornerRadius=""8"" Padding=""12,5"">
                                    <TextBlock x:Name=""txtCardCounter"" Text=""1 / 56"" Foreground=""#4F46E5"" FontWeight=""Bold"" FontSize=""13""/>
                                </Border>
                            </Grid>

                            <!-- Quiz Direction Selector (JP->VI or VI->JP) -->
                            <Grid Grid.Row=""1"" Margin=""0,8,0,0"">
                                <StackPanel Orientation=""Horizontal"" VerticalAlignment=""Center"">
                                    <TextBlock Text=""Chiều khảo thẻ: "" Foreground=""#475569"" FontSize=""12"" FontWeight=""SemiBold"" VerticalAlignment=""Center"" Margin=""0,0,8,0""/>
                                    <Button x:Name=""btnDirJpToVi"" Content=""🇯🇵  Nhật → Việt"" Height=""29"" Padding=""12,0"" Margin=""0,0,6,0"" Background=""#4F46E5"" Foreground=""White"" FontSize=""11.5"" FontWeight=""Bold"" BorderThickness=""1"" BorderBrush=""#4F46E5"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                    <Button x:Name=""btnDirViToJp"" Content=""🇻🇳  Việt → Nhật"" Height=""29"" Padding=""12,0"" Background=""#F1F5F9"" Foreground=""#475569"" FontSize=""11.5"" FontWeight=""SemiBold"" BorderThickness=""1"" BorderBrush=""#E2E8F0"">
                                        <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""14""/></Style></Button.Resources>
                                    </Button>
                                </StackPanel>
                                <TextBlock Text=""Mẹo: Nhấn phím [D] để đổi nhanh Nhật ↔ Việt"" HorizontalAlignment=""Right"" VerticalAlignment=""Center"" Foreground=""#94A3B8"" FontSize=""11""/>
                            </Grid>
                        </Grid>
                    </Border>

                    <!-- Clean Fast Flashcard Container (zero shader blur overhead) -->
                    <Border x:Name=""cardContainer"" Grid.Row=""1"" Background=""White"" CornerRadius=""24"" BorderBrush=""#C7D2FE"" BorderThickness=""2"" Cursor=""Hand"" Margin=""120,4,120,8"">
                        <Grid Margin=""32"">
                            <Grid.RowDefinitions>
                                <RowDefinition Height=""Auto""/>
                                <RowDefinition Height=""*""/>
                                <RowDefinition Height=""Auto""/>
                            </Grid.RowDefinitions>

                            <TextBlock x:Name=""txtCardLesson"" Grid.Row=""0"" Text=""Bài 18"" Foreground=""#4F46E5"" FontWeight=""Bold"" FontSize=""13""/>
                            <TextBlock x:Name=""txtCardHint"" Grid.Row=""0"" Text=""Chạm vào thẻ để lật xem nghĩa ↻ (hoặc phím Space / Enter)"" HorizontalAlignment=""Right"" Foreground=""#94A3B8"" FontSize=""11.5""/>

                            <StackPanel Grid.Row=""1"" VerticalAlignment=""Center"" HorizontalAlignment=""Center"" MaxWidth=""760"">
                                <TextBlock x:Name=""txtCardSubText"" Text=""きょうし"" Foreground=""#6366F1"" FontSize=""20"" FontWeight=""SemiBold"" HorizontalAlignment=""Center"" TextWrapping=""Wrap"" TextAlignment=""Center""/>
                                <TextBlock x:Name=""txtCardMainText"" Text=""教師"" Foreground=""#0F172A"" FontSize=""52"" FontWeight=""Bold"" HorizontalAlignment=""Center"" Margin=""0,6,0,0"" TextWrapping=""Wrap"" TextAlignment=""Center""/>
                                <TextBlock x:Name=""txtCardExtraText"" Text=""[Hán Việt: GIÁO SƯ]"" Foreground=""#D97706"" FontSize=""14"" FontWeight=""Bold"" HorizontalAlignment=""Center"" Margin=""0,10,0,0"" TextWrapping=""Wrap"" TextAlignment=""Center""/>
                            </StackPanel>

                            <TextBlock Grid.Row=""2"" Text=""Phím tắt: [Space/Enter] Lật thẻ  •  [← / →] Trước/Tiếp  •  [↑] Đã thuộc  •  [S] Yêu thích  •  [R] Trộn thẻ  •  [D] Đổi chiều"" HorizontalAlignment=""Center"" Foreground=""#94A3B8"" FontSize=""11""/>
                        </Grid>
                    </Border>

                    <StackPanel Grid.Row=""2"" Orientation=""Horizontal"" HorizontalAlignment=""Center"" VerticalAlignment=""Center"">
                        <Button x:Name=""btnCardPrev"" Content=""⬅  Từ trước"" Width=""120"" Height=""44"" Background=""#E2E8F0"" Foreground=""#334155"" FontSize=""12.5"" Margin=""0,0,10,0"" BorderThickness=""0"">
                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""12""/></Style></Button.Resources>
                        </Button>
                        <Button x:Name=""btnCardFlip"" Content=""🔄  Lật Mặt Thẻ"" Width=""150"" Height=""44"" Background=""#4F46E5"" Foreground=""White"" FontSize=""13"" Margin=""0,0,10,0"" BorderThickness=""0"">
                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""12""/></Style></Button.Resources>
                        </Button>
                        <Button x:Name=""btnCardReview"" Content=""○  Chưa nhớ"" Width=""130"" Height=""44"" Background=""#FEE2E2"" Foreground=""#B91C1C"" FontSize=""12.5"" Margin=""0,0,10,0"" BorderThickness=""0"">
                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""12""/></Style></Button.Resources>
                        </Button>
                        <Button x:Name=""btnCardKnown"" Content=""✓  Đã thuộc"" Width=""130"" Height=""44"" Background=""#D1FAE5"" Foreground=""#047857"" FontSize=""12.5"" Margin=""0,0,10,0"" BorderThickness=""0"">
                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""12""/></Style></Button.Resources>
                        </Button>
                        <Button x:Name=""btnCardFav"" Content=""⭐  Yêu thích"" Width=""120"" Height=""44"" Background=""#FEF3C7"" Foreground=""#B45309"" FontSize=""12.5"" Margin=""0,0,10,0"" BorderThickness=""0"">
                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""12""/></Style></Button.Resources>
                        </Button>
                        <Button x:Name=""btnCardNext"" Content=""Từ tiếp theo  ➡"" Width=""135"" Height=""44"" Background=""#E2E8F0"" Foreground=""#334155"" FontSize=""12.5"" BorderThickness=""0"">
                            <Button.Resources><Style TargetType=""Border""><Setter Property=""CornerRadius"" Value=""12""/></Style></Button.Resources>
                        </Button>
                    </StackPanel>
                </Grid>
            </TabItem>

            <!-- TAB 3: KHÓA HỌC & TIẾN ĐỘ -->
            <TabItem>
                <Grid Margin=""22,14,22,18"">
                    <Grid.RowDefinitions>
                        <RowDefinition Height=""Auto""/>
                        <RowDefinition Height=""*""/>
                    </Grid.RowDefinitions>

                    <Border Grid.Row=""0"" Background=""White"" CornerRadius=""18"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Padding=""22"" Margin=""0,0,0,14"">
                        <Grid>
                            <Grid.RowDefinitions>
                                <RowDefinition Height=""Auto""/>
                                <RowDefinition Height=""Auto""/>
                                <RowDefinition Height=""Auto""/>
                            </Grid.RowDefinitions>

                            <Grid Grid.Row=""0"" Margin=""0,0,0,10"">
                                <TextBlock Text=""🎯 TIẾN ĐỘ HỌC N3 SOUMATOME CỦA BẠN"" Foreground=""#3730A3"" FontWeight=""Bold"" FontSize=""14""/>
                                <TextBlock x:Name=""txtHubMasteredSummary"" Text=""Đã thuộc: 0 / 601 từ (0%)"" HorizontalAlignment=""Right"" Foreground=""#059669"" FontWeight=""Bold"" FontSize=""13""/>
                            </Grid>

                            <ProgressBar x:Name=""pbHubOverall"" Grid.Row=""1"" Height=""12"" Background=""#E2E8F0"" Foreground=""#10B981"" BorderThickness=""0"" Margin=""0,0,0,14""/>

                            <Grid Grid.Row=""2"">
                                <Grid.ColumnDefinitions>
                                    <ColumnDefinition Width=""*""/>
                                    <ColumnDefinition Width=""*""/>
                                    <ColumnDefinition Width=""*""/>
                                    <ColumnDefinition Width=""*""/>
                                    <ColumnDefinition Width=""*""/>
                                </Grid.ColumnDefinitions>

                                <Border Grid.Column=""0"" Background=""#EEF2FF"" CornerRadius=""12"" Padding=""14,10"" Margin=""0,0,8,0"">
                                    <StackPanel>
                                        <TextBlock Text=""TỔNG TỪ VỰNG"" Foreground=""#4338CA"" FontSize=""10.5"" FontWeight=""Bold""/>
                                        <TextBlock x:Name=""txtHubTotalWords"" Text=""601"" Foreground=""#312E81"" FontSize=""20"" FontWeight=""Bold"" Margin=""0,4,0,0""/>
                                    </StackPanel>
                                </Border>
                                <Border Grid.Column=""1"" Background=""#F1F5F9"" CornerRadius=""12"" Padding=""14,10"" Margin=""0,0,8,0"">
                                    <StackPanel>
                                        <TextBlock Text=""BÀI HỌC N3"" Foreground=""#475569"" FontSize=""10.5"" FontWeight=""Bold""/>
                                        <TextBlock x:Name=""txtHubTotalLessons"" Text=""14 bài"" Foreground=""#1E293B"" FontSize=""20"" FontWeight=""Bold"" Margin=""0,4,0,0""/>
                                    </StackPanel>
                                </Border>
                                <Border Grid.Column=""2"" Background=""#ECFDF5"" CornerRadius=""12"" Padding=""14,10"" Margin=""0,0,8,0"">
                                    <StackPanel>
                                        <TextBlock Text=""ĐÃ THUỘC"" Foreground=""#047857"" FontSize=""10.5"" FontWeight=""Bold""/>
                                        <TextBlock x:Name=""txtHubMasteredWords"" Text=""0"" Foreground=""#065F46"" FontSize=""20"" FontWeight=""Bold"" Margin=""0,4,0,0""/>
                                    </StackPanel>
                                </Border>
                                <Border Grid.Column=""3"" Background=""#FEF2F2"" CornerRadius=""12"" Padding=""14,10"" Margin=""0,0,8,0"">
                                    <StackPanel>
                                        <TextBlock Text=""CẦN ÔN TẬP"" Foreground=""#B91C1C"" FontSize=""10.5"" FontWeight=""Bold""/>
                                        <TextBlock x:Name=""txtHubUnlearnedWords"" Text=""601"" Foreground=""#991B1B"" FontSize=""20"" FontWeight=""Bold"" Margin=""0,4,0,0""/>
                                    </StackPanel>
                                </Border>
                                <Border Grid.Column=""4"" Background=""#FEF3C7"" CornerRadius=""12"" Padding=""14,10"">
                                    <StackPanel>
                                        <TextBlock Text=""YÊU THÍCH"" Foreground=""#B45309"" FontSize=""10.5"" FontWeight=""Bold""/>
                                        <TextBlock x:Name=""txtHubFavWords"" Text=""0"" Foreground=""#92400E"" FontSize=""20"" FontWeight=""Bold"" Margin=""0,4,0,0""/>
                                    </StackPanel>
                                </Border>
                            </Grid>
                        </Grid>
                    </Border>

                    <Border Grid.Row=""1"" Background=""White"" CornerRadius=""18"" BorderBrush=""#E2E8F0"" BorderThickness=""1"" Padding=""16"">
                        <ScrollViewer VerticalScrollBarVisibility=""Auto"">
                            <StackPanel>
                                <TextBlock Text=""DANH SÁCH 14 BÀI HỌC VÀ TIẾN ĐỘ TỪNG BÀI:"" Foreground=""#475569"" FontWeight=""Bold"" FontSize=""12"" Margin=""4,0,0,12""/>
                                <WrapPanel x:Name=""panelLessonCards""/>
                            </StackPanel>
                        </ScrollViewer>
                    </Border>
                </Grid>
            </TabItem>
        </TabControl>
    </Grid>
</Window>";
    }

    private void BindControls()
    {
        mainTabs = (TabControl)mainWindow.FindName("mainTabs");

        // Header Stats
        headerStatWords = (TextBlock)mainWindow.FindName("headerStatWords");
        headerStatLessons = (TextBlock)mainWindow.FindName("headerStatLessons");
        headerStatFavs = (TextBlock)mainWindow.FindName("headerStatFavs");
        headerStatMastered = (TextBlock)mainWindow.FindName("headerStatMastered");

        // Top Navigation buttons
        navBtnSearch = (Button)mainWindow.FindName("navBtnSearch");
        navBtnAI = (Button)mainWindow.FindName("navBtnAI");
        navBtnFlashcard = (Button)mainWindow.FindName("navBtnFlashcard");
        navBtnCourse = (Button)mainWindow.FindName("navBtnCourse");

        btnToggleFurigana = (Button)mainWindow.FindName("btnToggleFurigana");
        btnToggleKanji = (Button)mainWindow.FindName("btnToggleKanji");
        btnToggleMeaning = (Button)mainWindow.FindName("btnToggleMeaning");
        btnToggleHanViet = (Button)mainWindow.FindName("btnToggleHanViet");

        btnToggleFurigana.Click += (s, e) => ToggleDisplayOption(0);
        btnToggleKanji.Click += (s, e) => ToggleDisplayOption(1);
        btnToggleMeaning.Click += (s, e) => ToggleDisplayOption(2);
        btnToggleHanViet.Click += (s, e) => ToggleDisplayOption(3);

        navBtnSearch.Click += (s, e) => SwitchTab(0);
        navBtnAI.Click += (s, e) => SwitchTab(1);
        navBtnFlashcard.Click += (s, e) =>
        {
            SwitchTab(2);
            if (flashcardList == null || flashcardList.Count == 0) InitFlashcards(0);
        };
        navBtnCourse.Click += (s, e) => { SwitchTab(3); RefreshCourseHub(); };

        // Search Tab
        txtSearch = (TextBox)mainWindow.FindName("txtSearch");
        txtSearchPlaceholder = (TextBlock)mainWindow.FindName("txtSearchPlaceholder");
        cbLessonFilter = (ComboBox)mainWindow.FindName("cbLessonFilter");
        btnFilterAll = (Button)mainWindow.FindName("btnFilterAll");
        btnFilterFav = (Button)mainWindow.FindName("btnFilterFav");
        btnFilterUnlearned = (Button)mainWindow.FindName("btnFilterUnlearned");
        btnFilterMastered = (Button)mainWindow.FindName("btnFilterMastered");
        btnSearchShuffle = (Button)mainWindow.FindName("btnSearchShuffle");
        btnSearchResetOrder = (Button)mainWindow.FindName("btnSearchResetOrder");
        btnSearchPracticeShuffle = (Button)mainWindow.FindName("btnSearchPracticeShuffle");
        txtResultCount = (TextBlock)mainWindow.FindName("txtResultCount");
        lstVocabCards = (ListBox)mainWindow.FindName("lstVocabCards");
        txtEmptySearch = (TextBlock)mainWindow.FindName("txtEmptySearch");
        pnlDetailCard = (Border)mainWindow.FindName("pnlDetailCard");

        txtDetailLesson = (TextBlock)mainWindow.FindName("txtDetailLesson");
        txtDetailLevel = (TextBlock)mainWindow.FindName("txtDetailLevel");
        txtDetailWordType = (TextBlock)mainWindow.FindName("txtDetailWordType");
        borderDetailHanViet = (Border)mainWindow.FindName("borderDetailHanViet");
        txtDetailHanViet = (TextBlock)mainWindow.FindName("txtDetailHanViet");
        txtDetailHiragana = (TextBlock)mainWindow.FindName("txtDetailHiragana");
        txtDetailKanji = (TextBlock)mainWindow.FindName("txtDetailKanji");
        txtDetailRomaji = (TextBlock)mainWindow.FindName("txtDetailRomaji");
        txtDetailMeaning = (TextBlock)mainWindow.FindName("txtDetailMeaning");
        txtDetailExJp = (TextBlock)mainWindow.FindName("txtDetailExJp");
        txtDetailExVi = (TextBlock)mainWindow.FindName("txtDetailExVi");
        txtDetailNote = (TextBlock)mainWindow.FindName("txtDetailNote");

        MouseButtonEventHandler revealDetail = (s, e) =>
        {
            if (selectedDisplay != null && !detailRevealOverride && (!ShowFurigana || !ShowKanji || !ShowMeaning || !ShowHanViet))
            {
                detailRevealOverride = true;
                ShowVocabDetail(selectedDisplay);
            }
        };
        txtDetailHiragana.MouseLeftButtonUp += revealDetail;
        txtDetailKanji.MouseLeftButtonUp += revealDetail;
        txtDetailMeaning.MouseLeftButtonUp += revealDetail;
        if (borderDetailHanViet != null) borderDetailHanViet.MouseLeftButtonUp += revealDetail;
        borderExSection = (Border)mainWindow.FindName("borderExSection");
        borderNoteSection = (Border)mainWindow.FindName("borderNoteSection");
        btnDetailFav = (Button)mainWindow.FindName("btnDetailFav");
        btnDetailMastered = (Button)mainWindow.FindName("btnDetailMastered");
        btnDetailCopy = (Button)mainWindow.FindName("btnDetailCopy");
        btnDetailAskAi = (Button)mainWindow.FindName("btnDetailAskAi");

        // Routed click handler for all star buttons in virtualized ListBox
        lstVocabCards.AddHandler(Button.ClickEvent, new RoutedEventHandler((s, e) =>
        {
            var btn = e.OriginalSource as Button;
            if (btn != null && btn.Name == "btnRowStar")
            {
                e.Handled = true;
                var disp = btn.Tag as VocabDisplayItem;
                if (disp != null)
                {
                    ToggleFavorite(disp.Id);
                    if (selectedDisplay != null && selectedDisplay.Id == disp.Id) UpdateDetailInspectorActions();
                    if (searchStatusFilter == 1) ApplySearchFilter();
                }
            }
        }));

        lstVocabCards.SelectionChanged += (s, e) =>
        {
            var disp = lstVocabCards.SelectedItem as VocabDisplayItem;
            if (disp != null) ShowVocabDetail(disp);
        };

        // Debounce timer for typing smoothness (85ms)
        searchDebounceTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(85) };
        searchDebounceTimer.Tick += (s, e) =>
        {
            searchDebounceTimer.Stop();
            ApplySearchFilter();
        };

        txtSearch.TextChanged += (s, e) =>
        {
            txtSearchPlaceholder.Visibility = string.IsNullOrEmpty(txtSearch.Text) ? Visibility.Visible : Visibility.Collapsed;
            searchDebounceTimer.Stop();
            searchDebounceTimer.Start();
        };

        cbLessonFilter.SelectionChanged += (s, e) => ApplySearchFilter();

        btnFilterAll.Click += (s, e) => SetSearchStatusFilter(0);
        btnFilterFav.Click += (s, e) => SetSearchStatusFilter(1);
        btnFilterUnlearned.Click += (s, e) => SetSearchStatusFilter(2);
        btnFilterMastered.Click += (s, e) => SetSearchStatusFilter(3);

        btnSearchShuffle.Click += (s, e) =>
        {
            isSearchShuffled = true;
            UpdateSearchShuffleButtons();
            ApplySearchFilter();
        };
        btnSearchResetOrder.Click += (s, e) =>
        {
            isSearchShuffled = false;
            UpdateSearchShuffleButtons();
            ApplySearchFilter();
        };
        btnSearchPracticeShuffle.Click += (s, e) =>
        {
            int selectedLesson = GetSelectedSearchLesson();
            int fcMode = (searchStatusFilter == 2) ? 1 : (searchStatusFilter == 1 ? 2 : 0);
            OpenFlashcardReview(selectedLesson, fcMode, 1);
        };

        btnDetailFav.Click += (s, e) =>
        {
            if (selectedDisplay != null)
            {
                ToggleFavorite(selectedDisplay.Id);
                UpdateDetailInspectorActions();
                if (searchStatusFilter == 1) ApplySearchFilter();
            }
        };

        btnDetailMastered.Click += (s, e) =>
        {
            if (selectedDisplay != null)
            {
                ToggleMastered(selectedDisplay.Id);
                UpdateDetailInspectorActions();
                if (searchStatusFilter == 2 || searchStatusFilter == 3) ApplySearchFilter();
            }
        };

        btnDetailCopy.Click += (s, e) =>
        {
            if (selectedDisplay != null)
            {
                var v = selectedDisplay.Item;
                string text = string.Format("{0} ({1}) - {2}\nVí dụ: {3}\n{4}",
                    v.kanji, v.hiragana, v.meaning, v.exampleJp, v.exampleVi);
                try { Clipboard.SetText(text); } catch { }
                MessageBox.Show("Đã sao chép từ vựng vào bộ nhớ tạm!", "NihonGO", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        };

        btnDetailAskAi.Click += (s, e) =>
        {
            if (selectedDisplay != null)
            {
                var v = selectedDisplay.Item;
                SwitchTab(1);
                string q = string.Format("Từ {0} ({1}) ở bài {2} nghĩa là gì?", v.kanji, v.hiragana, v.lesson);
                SendAiMessage(q);
            }
        };

        // AI Tab
        panelChatMessages = (StackPanel)mainWindow.FindName("panelChatMessages");
        scrollChat = (ScrollViewer)mainWindow.FindName("scrollChat");
        txtAiInput = (TextBox)mainWindow.FindName("txtAiInput");
        btnAiSend = (Button)mainWindow.FindName("btnAiSend");
        var panelPromptChips = (WrapPanel)mainWindow.FindName("panelPromptChips");

        string[] quickPrompts = new string[] {
            "Phân biệt Kyoushi và Sensei",
            "Phân biệt 建設 và 建築",
            "Phân biệt 原料 và 材料",
            "Phân biệt 天然 và 人工",
            "Phân biệt 都会 và 田舎",
            "Phân biệt 通訳 và 翻訳",
            "Phân biệt 先輩 và 後輩",
            "Từ Kyoshi ở bài nào?",
            "Từ 首相 ở bài nào?",
            "Bài 19 có từ gì?",
            "Bài 20 có dụng cụ gì?",
            "Bài 21 có hiện tượng gì?",
            "Bài 22 có động thực vật gì?"
        };

        foreach (string prompt in quickPrompts)
        {
            Button chip = new Button
            {
                Content = prompt,
                Background = Brushes.White,
                Foreground = BrushPrimary,
                FontSize = 11.5,
                Padding = new Thickness(10, 5, 10, 5),
                Margin = new Thickness(0, 0, 8, 6),
                BorderBrush = Freeze(224, 231, 255),
                BorderThickness = new Thickness(1)
            };
            chip.Resources.Add(typeof(Border), new Style(typeof(Border)) { Setters = { new Setter(Border.CornerRadiusProperty, new CornerRadius(8)) } });
            string captured = prompt;
            chip.Click += (s, e) => SendAiMessage(captured);
            panelPromptChips.Children.Add(chip);
        }

        btnAiSend.Click += (s, e) =>
        {
            if (!string.IsNullOrWhiteSpace(txtAiInput.Text))
            {
                SendAiMessage(txtAiInput.Text.Trim());
                txtAiInput.Clear();
            }
        };

        txtAiInput.KeyDown += (s, e) =>
        {
            if (e.Key == Key.Enter)
            {
                e.Handled = true;
                if (!string.IsNullOrWhiteSpace(txtAiInput.Text))
                {
                    SendAiMessage(txtAiInput.Text.Trim());
                    txtAiInput.Clear();
                }
            }
        };

        // Flashcard Tab
        cbFlashcardLesson = (ComboBox)mainWindow.FindName("cbFlashcardLesson");
        cbFlashcardFilter = (ComboBox)mainWindow.FindName("cbFlashcardFilter");
        btnCardShuffle = (Button)mainWindow.FindName("btnCardShuffle");
        btnDirJpToVi = (Button)mainWindow.FindName("btnDirJpToVi");
        btnDirViToJp = (Button)mainWindow.FindName("btnDirViToJp");
        txtCardShuffleStatus = (TextBlock)mainWindow.FindName("txtCardShuffleStatus");
        txtCardCounter = (TextBlock)mainWindow.FindName("txtCardCounter");
        pbCardMastery = (ProgressBar)mainWindow.FindName("pbCardMastery");
        txtCardMasteryPercent = (TextBlock)mainWindow.FindName("txtCardMasteryPercent");
        cardContainer = (Border)mainWindow.FindName("cardContainer");
        txtCardLesson = (TextBlock)mainWindow.FindName("txtCardLesson");
        txtCardHint = (TextBlock)mainWindow.FindName("txtCardHint");
        txtCardMainText = (TextBlock)mainWindow.FindName("txtCardMainText");
        txtCardSubText = (TextBlock)mainWindow.FindName("txtCardSubText");
        txtCardExtraText = (TextBlock)mainWindow.FindName("txtCardExtraText");

        btnCardPrev = (Button)mainWindow.FindName("btnCardPrev");
        btnCardFlip = (Button)mainWindow.FindName("btnCardFlip");
        btnCardNext = (Button)mainWindow.FindName("btnCardNext");
        btnCardKnown = (Button)mainWindow.FindName("btnCardKnown");
        btnCardReview = (Button)mainWindow.FindName("btnCardReview");
        btnCardFav = (Button)mainWindow.FindName("btnCardFav");

        cardContainer.MouseLeftButtonUp += (s, e) => FlipCurrentFlashcard();
        btnCardFlip.Click += (s, e) => FlipCurrentFlashcard();
        btnCardPrev.Click += (s, e) => PrevFlashcard();
        btnCardNext.Click += (s, e) => NextFlashcard();

        btnCardKnown.Click += (s, e) =>
        {
            if (flashcardList.Count == 0) return;
            var disp = flashcardList[flashcardIndex];
            if (!masteredIds.Contains(disp.Id))
            {
                masteredIds.Add(disp.Id);
                disp.IsMastered = true;
                isHubDirty = true;
                SaveUserProgress();
                UpdateStatsUI();
            }
            NextFlashcard();
        };

        btnCardReview.Click += (s, e) =>
        {
            if (flashcardList.Count == 0) return;
            var disp = flashcardList[flashcardIndex];
            if (masteredIds.Contains(disp.Id))
            {
                masteredIds.Remove(disp.Id);
                disp.IsMastered = false;
                isHubDirty = true;
                SaveUserProgress();
                UpdateStatsUI();
            }
            NextFlashcard();
        };

        btnCardFav.Click += (s, e) =>
        {
            if (flashcardList.Count == 0) return;
            ToggleFavorite(flashcardList[flashcardIndex].Id);
            UpdateFlashcardFavButton();
        };

        btnCardShuffle.Click += (s, e) => ShuffleFlashcards();
        btnDirJpToVi.Click += (s, e) => SetFlashcardDirection(0);
        btnDirViToJp.Click += (s, e) => SetFlashcardDirection(1);
        cbFlashcardLesson.SelectionChanged += (s, e) => { if (!isUpdatingFlashcardFilters) InitFlashcards(0); };
        cbFlashcardFilter.SelectionChanged += (s, e) => { if (!isUpdatingFlashcardFilters) InitFlashcards(0); };
        UpdateShuffleStatusUI();
        UpdateFlashcardDirectionButtons();

        // Course Hub Controls
        txtHubMasteredSummary = (TextBlock)mainWindow.FindName("txtHubMasteredSummary");
        pbHubOverall = (ProgressBar)mainWindow.FindName("pbHubOverall");
        txtHubTotalWords = (TextBlock)mainWindow.FindName("txtHubTotalWords");
        txtHubTotalLessons = (TextBlock)mainWindow.FindName("txtHubTotalLessons");
        txtHubMasteredWords = (TextBlock)mainWindow.FindName("txtHubMasteredWords");
        txtHubUnlearnedWords = (TextBlock)mainWindow.FindName("txtHubUnlearnedWords");
        txtHubFavWords = (TextBlock)mainWindow.FindName("txtHubFavWords");
        panelLessonCards = (WrapPanel)mainWindow.FindName("panelLessonCards");

        // Welcome AI message
        AppendAiBubble("👋 Xin chào! Tôi là Trợ Lý AI của phần mềm NihonGO Studio.\n\n" +
            "Tôi có thể hỗ trợ bạn học tập và giải đáp ngay lập tức:\n" +
            "• Tra vị trí bài học: \"Từ Kyoshi ở bài nào?\", \"Bài 19 có từ gì?\"\n" +
            "• Phân biệt cặp từ dễ nhầm: \"Phân biệt Kyoushi và Sensei\", \"Phân biệt 建設 và 建築\", \"Phân biệt 原料 và 材料\"...\n" +
            "• Giải nghĩa chi tiết từ vựng và câu ví dụ minh họa thực tế.\n\n" +
            "Hãy thử bấm vào các nút gợi ý nhanh ở trên hoặc nhập câu hỏi của bạn nhé!");
    }

    private void SetSearchStatusFilter(int filterIndex)
    {
        searchStatusFilter = filterIndex;

        btnFilterAll.Background = (filterIndex == 0) ? BrushPrimary : BrushSubtle;
        btnFilterAll.Foreground = (filterIndex == 0) ? Brushes.White : BrushSlate;

        btnFilterFav.Background = (filterIndex == 1) ? BrushAmberText : BrushSubtle;
        btnFilterFav.Foreground = (filterIndex == 1) ? Brushes.White : BrushSlate;

        btnFilterUnlearned.Background = (filterIndex == 2) ? BrushRed : BrushSubtle;
        btnFilterUnlearned.Foreground = (filterIndex == 2) ? Brushes.White : BrushSlate;

        btnFilterMastered.Background = (filterIndex == 3) ? BrushGreen : BrushSubtle;
        btnFilterMastered.Foreground = (filterIndex == 3) ? Brushes.White : BrushSlate;

        ApplySearchFilter();
    }

    private void SwitchTab(int index)
    {
        mainTabs.SelectedIndex = index;

        Button[] btns = new Button[] { navBtnSearch, navBtnAI, navBtnFlashcard, navBtnCourse };
        for (int i = 0; i < btns.Length; i++)
        {
            if (btns[i] == null) continue;
            btns[i].Background = (i == index) ? BrushPrimary : Brushes.Transparent;
            btns[i].Foreground = (i == index) ? Brushes.White : BrushSlate;
            btns[i].FontWeight = (i == index) ? FontWeights.Bold : FontWeights.SemiBold;
        }
    }

    private void OnWindowKeyDown(object sender, KeyEventArgs e)
    {
        if (mainTabs.SelectedIndex == 2) // Flashcard Tab
        {
            if (e.Key == Key.Space || e.Key == Key.Enter)
            {
                e.Handled = true;
                FlipCurrentFlashcard();
            }
            else if (e.Key == Key.Left)
            {
                e.Handled = true;
                PrevFlashcard();
            }
            else if (e.Key == Key.Right)
            {
                e.Handled = true;
                NextFlashcard();
            }
            else if (e.Key == Key.Up)
            {
                e.Handled = true;
                if (flashcardList.Count > 0)
                {
                    var disp = flashcardList[flashcardIndex];
                    if (!masteredIds.Contains(disp.Id))
                    {
                        masteredIds.Add(disp.Id);
                        disp.IsMastered = true;
                        isHubDirty = true;
                        SaveUserProgress();
                        UpdateStatsUI();
                    }
                    NextFlashcard();
                }
            }
            else if (e.Key == Key.S)
            {
                e.Handled = true;
                if (flashcardList.Count > 0)
                {
                    ToggleFavorite(flashcardList[flashcardIndex].Id);
                    UpdateFlashcardFavButton();
                }
            }
            else if (e.Key == Key.R)
            {
                e.Handled = true;
                ShuffleFlashcards();
            }
            else if (e.Key == Key.D)
            {
                e.Handled = true;
                SetFlashcardDirection(flashcardDirection == 0 ? 1 : 0);
            }
        }
    }

    private void ToggleFavorite(string id)
    {
        if (string.IsNullOrEmpty(id)) return;
        bool nowFav;
        if (favoriteIds.Contains(id)) { favoriteIds.Remove(id); nowFav = false; }
        else { favoriteIds.Add(id); nowFav = true; }

        VocabDisplayItem disp;
        if (displayById.TryGetValue(id, out disp))
        {
            disp.IsFavorite = nowFav;
        }
        isHubDirty = true;
        SaveUserProgress();
        UpdateStatsUI();
    }

    private void ToggleMastered(string id)
    {
        if (string.IsNullOrEmpty(id)) return;
        bool nowMastered;
        if (masteredIds.Contains(id)) { masteredIds.Remove(id); nowMastered = false; }
        else { masteredIds.Add(id); nowMastered = true; }

        VocabDisplayItem disp;
        if (displayById.TryGetValue(id, out disp))
        {
            disp.IsMastered = nowMastered;
        }
        isHubDirty = true;
        SaveUserProgress();
        UpdateStatsUI();
    }

    private void LoadUserProgress()
    {
        try
        {
            string baseDir = AppDomain.CurrentDomain.BaseDirectory;
            string progressPath = Path.Combine(baseDir, "user_progress.json");
            if (File.Exists(progressPath))
            {
                string json = File.ReadAllText(progressPath, Encoding.UTF8);
                JavaScriptSerializer js = new JavaScriptSerializer();
                UserProgress up = js.Deserialize<UserProgress>(json);
                if (up != null)
                {
                    if (up.favorites != null) favoriteIds = new HashSet<string>(up.favorites);
                    if (up.mastered != null) masteredIds = new HashSet<string>(up.mastered);
                    ShowFurigana = up.showFurigana ?? true;
                    ShowKanji = up.showKanji ?? true;
                    ShowMeaning = up.showMeaning ?? true;
                    ShowHanViet = up.showHanViet ?? true;
                    flashcardDirection = (up.flashcardDirection == 1) ? 1 : 0;
                }
            }
        }
        catch { }
        UpdateDisplayOptionButtons();
        UpdateFlashcardDirectionButtons();
    }

    private void SaveUserProgress()
    {
        try
        {
            string baseDir = AppDomain.CurrentDomain.BaseDirectory;
            string progressPath = Path.Combine(baseDir, "user_progress.json");
            UserProgress up = new UserProgress
            {
                favorites = new List<string>(favoriteIds),
                mastered = new List<string>(masteredIds),
                showFurigana = ShowFurigana,
                showKanji = ShowKanji,
                showMeaning = ShowMeaning,
                showHanViet = ShowHanViet,
                flashcardDirection = flashcardDirection
            };
            JavaScriptSerializer js = new JavaScriptSerializer();
            string json = js.Serialize(up);
            File.WriteAllText(progressPath, json, Encoding.UTF8);
        }
        catch { }
    }

    private void SetFlashcardDirection(int dir)
    {
        flashcardDirection = (dir == 1) ? 1 : 0;
        isCardFlipped = false;
        UpdateFlashcardDirectionButtons();
        SaveUserProgress();
        if (flashcardList != null && flashcardList.Count > 0) ShowCurrentFlashcard();
    }

    private void UpdateFlashcardDirectionButtons()
    {
        if (btnDirJpToVi == null || btnDirViToJp == null) return;
        bool isVi = (flashcardDirection == 1);

        btnDirJpToVi.Background = isVi ? BrushSubtle : BrushPrimary;
        btnDirJpToVi.Foreground = isVi ? BrushSlate : Brushes.White;
        btnDirJpToVi.BorderBrush = isVi ? BrushBorder : BrushPrimary;
        btnDirJpToVi.FontWeight = isVi ? FontWeights.SemiBold : FontWeights.Bold;

        btnDirViToJp.Background = isVi ? BrushPrimary : BrushSubtle;
        btnDirViToJp.Foreground = isVi ? Brushes.White : BrushSlate;
        btnDirViToJp.BorderBrush = isVi ? BrushPrimary : BrushBorder;
        btnDirViToJp.FontWeight = isVi ? FontWeights.Bold : FontWeights.SemiBold;
    }

    private void ToggleDisplayOption(int which)
    {
        if (which == 0) ShowFurigana = !ShowFurigana;
        else if (which == 1) ShowKanji = !ShowKanji;
        else if (which == 2) ShowMeaning = !ShowMeaning;
        else if (which == 3) ShowHanViet = !ShowHanViet;

        detailRevealOverride = false;
        UpdateDisplayOptionButtons();
        SaveUserProgress();

        for (int i = 0; i < allDisplayVocabs.Count; i++)
        {
            allDisplayVocabs[i].RefreshDisplayFlags();
        }
        if (selectedDisplay != null) ShowVocabDetail(selectedDisplay);
        if (flashcardList != null && flashcardList.Count > 0) ShowCurrentFlashcard();
    }

    private void UpdateDisplayOptionButtons()
    {
        ApplyTogglePillStyle(btnToggleFurigana, ShowFurigana, "Furigana");
        ApplyTogglePillStyle(btnToggleKanji, ShowKanji, "Kanji");
        ApplyTogglePillStyle(btnToggleMeaning, ShowMeaning, "Nghĩa");
        ApplyTogglePillStyle(btnToggleHanViet, ShowHanViet, "Hán Việt");
    }

    private void ApplyTogglePillStyle(Button btn, bool active, string label)
    {
        if (btn == null) return;
        btn.Content = (active ? "✓ " : "✕ ") + label;
        btn.Background = active ? BrushIndigoSoft : BrushSubtle;
        btn.Foreground = active ? BrushPrimary : BrushMuted;
        btn.BorderBrush = active ? BrushIndigoLight : BrushBorder;
    }

    private void LoadData()
    {
        try
        {
            string json = null;
            string baseDir = AppDomain.CurrentDomain.BaseDirectory;

            string[] candidatePaths = new string[] {
                Path.Combine(baseDir, "vocab_data.json"),
                Path.Combine(Environment.CurrentDirectory, "vocab_data.json"),
                Path.Combine(baseDir, "..", "vocab_data.json"),
                Path.Combine(baseDir, "apppc", "vocab_data.json")
            };

            foreach (string p in candidatePaths)
            {
                if (File.Exists(p))
                {
                    try
                    {
                        json = File.ReadAllText(p, Encoding.UTF8);
                        if (!string.IsNullOrEmpty(json)) break;
                    }
                    catch { }
                }
            }

            if (string.IsNullOrEmpty(json))
            {
                var asm = Assembly.GetExecutingAssembly();
                string[] resNames = asm.GetManifestResourceNames();
                foreach (string rName in resNames)
                {
                    if (rName.EndsWith("vocab_data.json", StringComparison.OrdinalIgnoreCase))
                    {
                        using (var stream = asm.GetManifestResourceStream(rName))
                        {
                            if (stream != null)
                            {
                                using (var reader = new StreamReader(stream, Encoding.UTF8))
                                {
                                    json = reader.ReadToEnd();
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            if (!string.IsNullOrEmpty(json))
            {
                string[] lines = json.Split(new char[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries);
                StringBuilder cleanSb = new StringBuilder();
                foreach (string line in lines)
                {
                    if (line.Trim().StartsWith("//")) continue;
                    cleanSb.AppendLine(line);
                }

                JavaScriptSerializer js = new JavaScriptSerializer();
                js.MaxJsonLength = int.MaxValue;
                allVocabs = js.Deserialize<List<VocabItem>>(cleanSb.ToString()) ?? new List<VocabItem>();
            }

            // Build pre-normalized ViewModels once!
            allDisplayVocabs.Clear();
            displayById.Clear();
            SortedDictionary<int, int> lessonCounts = new SortedDictionary<int, int>();

            foreach (var v in allVocabs)
            {
                if (!lessonCounts.ContainsKey(v.lesson)) lessonCounts[v.lesson] = 0;
                lessonCounts[v.lesson]++;

                string mNorm = RemoveDiacritics(v.meaning ?? "");
                string hvNorm = RemoveDiacritics(v.hanviet ?? "");
                string[] rParts = (v.romaji ?? "").Split(new char[] { '/', ',' }, StringSplitOptions.RemoveEmptyEntries);
                for (int i = 0; i < rParts.Length; i++) rParts[i] = NormalizeRomaji(rParts[i]);

                var disp = new VocabDisplayItem(v, mNorm, hvNorm, rParts)
                {
                    IsFavorite = favoriteIds.Contains(v.id),
                    IsMastered = masteredIds.Contains(v.id)
                };
                allDisplayVocabs.Add(disp);
                displayById[v.id] = disp;
            }

            cbLessonFilter.Items.Clear();
            cbLessonFilter.Items.Add(string.Format("Tất cả bài học ({0} từ)", allVocabs.Count));
            cbFlashcardLesson.Items.Clear();
            cbFlashcardLesson.Items.Add(string.Format("Tất cả bài học ({0} từ)", allVocabs.Count));

            foreach (var kvp in lessonCounts)
            {
                string itemText = string.Format("Bài {0} ({1} từ)", kvp.Key, kvp.Value);
                cbLessonFilter.Items.Add(itemText);
                cbFlashcardLesson.Items.Add(itemText);
            }

            cbLessonFilter.SelectedIndex = 0;
            cbFlashcardLesson.SelectedIndex = 0;

            UpdateStatsUI();
            ApplySearchFilter();
        }
        catch (Exception ex)
        {
            MessageBox.Show("Lỗi khi tải dữ liệu từ vựng: " + ex.Message, "NihonGO", MessageBoxButton.OK, MessageBoxImage.Warning);
        }
    }

    private void UpdateStatsUI()
    {
        int total = allVocabs.Count;
        int mCount = masteredIds.Count;
        int favCount = favoriteIds.Count;
        int pct = total > 0 ? (mCount * 100 / total) : 0;

        if (headerStatWords != null) headerStatWords.Text = string.Format("{0} từ", total);
        if (headerStatLessons != null) headerStatLessons.Text = "14 bài";
        if (headerStatFavs != null) headerStatFavs.Text = string.Format("{0} sao", favCount);
        if (headerStatMastered != null) headerStatMastered.Text = string.Format("{0}/{1} ({2}%)", mCount, total, pct);

        if (flashcardList != null && flashcardList.Count > 0)
        {
            int deckMastered = 0;
            foreach (var d in flashcardList)
            {
                if (d.IsMastered) deckMastered++;
            }
            int deckPct = (deckMastered * 100) / flashcardList.Count;
            if (pbCardMastery != null) { pbCardMastery.Maximum = flashcardList.Count; pbCardMastery.Value = deckMastered; }
            if (txtCardMasteryPercent != null) txtCardMasteryPercent.Text = string.Format("{0}%", deckPct);
        }
    }

    private static string RemoveDiacritics(string text)
    {
        if (string.IsNullOrEmpty(text)) return "";
        string normalized = text.Normalize(NormalizationForm.FormD);
        StringBuilder sb = new StringBuilder(normalized.Length);
        foreach (char c in normalized)
        {
            UnicodeCategory uc = CharUnicodeInfo.GetUnicodeCategory(c);
            if (uc != UnicodeCategory.NonSpacingMark)
            {
                if (c == 'đ') sb.Append('d');
                else if (c == 'Đ') sb.Append('D');
                else sb.Append(c);
            }
        }
        return sb.ToString().ToLower().Trim();
    }

    private static string NormalizeRomaji(string text)
    {
        if (string.IsNullOrEmpty(text)) return "";
        return text.ToLower()
            .Replace("ou", "o").Replace("ō", "o")
            .Replace("uu", "u").Replace("ū", "u")
            .Replace("aa", "a").Replace("ā", "a")
            .Replace("ee", "e").Replace("ē", "e")
            .Replace("ii", "i").Replace("ī", "i")
            .Replace(" ", "").Replace("-", "").Replace("/", "");
    }

    private int GetLessonFromComboBox(ComboBox cb)
    {
        if (cb != null && cb.SelectedIndex > 0)
        {
            string s = cb.SelectedItem.ToString();
            int idxSpace = s.IndexOf('(');
            string part = idxSpace > 0 ? s.Substring(0, idxSpace) : s;
            part = part.Replace("Bài ", "").Trim();
            int val = -1;
            if (int.TryParse(part, out val)) return val;
        }
        return -1;
    }

    private int GetSelectedSearchLesson()
    {
        return GetLessonFromComboBox(cbLessonFilter);
    }

    private void ShuffleList<T>(List<T> list)
    {
        if (list == null || list.Count <= 1) return;
        int n = list.Count;
        while (n > 1)
        {
            n--;
            int k = rng.Next(n + 1);
            T temp = list[k];
            list[k] = list[n];
            list[n] = temp;
        }
    }

    private void UpdateSearchShuffleButtons()
    {
        if (btnSearchShuffle == null || btnSearchResetOrder == null) return;
        btnSearchResetOrder.Visibility = isSearchShuffled ? Visibility.Visible : Visibility.Collapsed;
        btnSearchShuffle.Content = isSearchShuffled ? "🔀 Trộn lại danh sách" : "🔀 Trộn danh sách";
        btnSearchShuffle.Background = isSearchShuffled ? BrushPrimary : BrushSubtle;
        btnSearchShuffle.Foreground = isSearchShuffled ? Brushes.White : BrushSlate;
    }

    private void UpdateShuffleStatusUI()
    {
        if (txtCardShuffleStatus != null)
        {
            txtCardShuffleStatus.Text = isFlashcardShuffled ? "🔀 Đang xáo trộn bài học" : "📖 Thứ tự giáo trình";
            txtCardShuffleStatus.Foreground = isFlashcardShuffled ? BrushPrimary : BrushMuted;
        }
    }

    private void OpenFlashcardReview(int lessonNum, int filterMode, int shuffleOverride)
    {
        isUpdatingFlashcardFilters = true;
        if (lessonNum <= 0)
        {
            cbFlashcardLesson.SelectedIndex = 0;
        }
        else
        {
            for (int i = 0; i < cbFlashcardLesson.Items.Count; i++)
            {
                if (cbFlashcardLesson.Items[i].ToString().StartsWith("Bài " + lessonNum + " "))
                {
                    cbFlashcardLesson.SelectedIndex = i;
                    break;
                }
            }
        }
        if (filterMode >= 0 && filterMode < cbFlashcardFilter.Items.Count)
        {
            cbFlashcardFilter.SelectedIndex = filterMode;
        }
        isUpdatingFlashcardFilters = false;

        SwitchTab(2);
        InitFlashcards(shuffleOverride);
    }

    private void ApplySearchFilter()
    {
        if (allDisplayVocabs.Count == 0) return;

        string rawQ = txtSearch != null ? txtSearch.Text.Trim() : "";
        string qNorm = RemoveDiacritics(rawQ);
        string qRomaji = NormalizeRomaji(rawQ);

        int selectedLesson = GetSelectedSearchLesson();

        bool hasQ = !string.IsNullOrEmpty(rawQ);
        var result = new List<VocabDisplayItem>(allDisplayVocabs.Count);

        for (int i = 0; i < allDisplayVocabs.Count; i++)
        {
            var d = allDisplayVocabs[i];

            if (selectedLesson != -1 && d.Lesson != selectedLesson) continue;
            if (searchStatusFilter == 1 && !d.IsFavorite) continue;
            if (searchStatusFilter == 2 && d.IsMastered) continue;
            if (searchStatusFilter == 3 && !d.IsMastered) continue;

            if (!hasQ)
            {
                result.Add(d);
                continue;
            }

            if (d.SearchKanji.Contains(rawQ) || d.SearchHira.Contains(rawQ))
            {
                result.Add(d);
                continue;
            }

            bool matchedRomaji = false;
            if (qRomaji.Length > 0 && d.SearchRomajiNorms != null)
            {
                for (int r = 0; r < d.SearchRomajiNorms.Length; r++)
                {
                    string rn = d.SearchRomajiNorms[r];
                    if (rn.Length > 0 && (rn.Contains(qRomaji) || qRomaji.Contains(rn)))
                    {
                        matchedRomaji = true;
                        break;
                    }
                }
            }
            if (matchedRomaji)
            {
                result.Add(d);
                continue;
            }

            if (d.SearchMeaningNorm.Contains(qNorm) || d.SearchHanVietNorm.Contains(qNorm) ||
                qNorm == d.Lesson.ToString() || qNorm == d.SearchLessonKey)
            {
                result.Add(d);
            }
        }

        if (isSearchShuffled && result.Count > 1)
        {
            ShuffleList(result);
        }

        // Virtualized binding — updates only ~12 visible cards instantaneously!
        lstVocabCards.ItemsSource = result;
        txtEmptySearch.Visibility = (result.Count == 0) ? Visibility.Visible : Visibility.Collapsed;

        if (txtResultCount != null)
        {
            txtResultCount.Text = isSearchShuffled
                ? string.Format("{0} từ (đã trộn)", result.Count)
                : string.Format("{0} từ tìm thấy", result.Count);
        }

        if (result.Count > 0)
        {
            lstVocabCards.SelectedIndex = 0;
            ShowVocabDetail(result[0]);
        }
        else
        {
            selectedDisplay = null;
        }
    }

    private void ShowVocabDetail(VocabDisplayItem disp)
    {
        if (disp != selectedDisplay) detailRevealOverride = false;
        selectedDisplay = disp;
        if (disp == null) return;
        var v = disp.Item;

        bool revFuri = ShowFurigana || detailRevealOverride;
        bool revKanji = ShowKanji || detailRevealOverride;
        bool revMeaning = ShowMeaning || detailRevealOverride;
        bool revHanViet = ShowHanViet || detailRevealOverride;

        txtDetailLesson.Text = string.Format("Bài {0} ({1})", v.lesson, v.lessonTitle ?? "Giáo trình");
        txtDetailLevel.Text = string.IsNullOrEmpty(v.level) ? "N3" : v.level;
        txtDetailWordType.Text = string.IsNullOrEmpty(v.wordType) ? "Từ vựng N3" : v.wordType;

        txtDetailHiragana.Text = revFuri ? (v.hiragana ?? "") : "👁️ Đang ẩn Furigana (nhấp vào đây để xem tạm)";
        txtDetailHiragana.Foreground = revFuri ? BrushIndigoLight : BrushMuted;
        txtDetailHiragana.Cursor = revFuri ? Cursors.Arrow : Cursors.Hand;

        txtDetailKanji.Text = revKanji ? (v.kanji ?? "") : "•••";
        txtDetailKanji.Foreground = revKanji ? BrushDarkText : BrushMuted;
        txtDetailKanji.Cursor = revKanji ? Cursors.Arrow : Cursors.Hand;

        txtDetailRomaji.Text = revFuri ? (v.romaji ?? "") : "";

        if (borderDetailHanViet != null)
        {
            borderDetailHanViet.Visibility = string.IsNullOrEmpty(v.hanviet) ? Visibility.Collapsed : Visibility.Visible;
            borderDetailHanViet.Background = revHanViet ? BrushAmberBg : BrushSubtle;
            borderDetailHanViet.Cursor = revHanViet ? Cursors.Arrow : Cursors.Hand;
        }
        txtDetailHanViet.Text = string.IsNullOrEmpty(v.hanviet) ? "" : (revHanViet ? ("[Hán Việt: " + v.hanviet + "]") : "👁️ Ẩn Hán Việt");
        txtDetailHanViet.Foreground = revHanViet ? BrushAmberText : BrushMuted;

        txtDetailMeaning.Text = revMeaning ? ("👉 " + (v.meaning ?? "")) : "👁️ Đang ẩn nghĩa tiếng Việt (nhấp vào đây để xem tạm)";
        txtDetailMeaning.Foreground = revMeaning ? BrushChatText : BrushMuted;
        txtDetailMeaning.Cursor = revMeaning ? Cursors.Arrow : Cursors.Hand;

        UpdateDetailInspectorActions();

        if (!string.IsNullOrEmpty(v.exampleJp))
        {
            borderExSection.Visibility = Visibility.Visible;
            txtDetailExJp.Text = "🇯🇵 " + v.exampleJp;
            txtDetailExVi.Text = revMeaning ? ("🇻🇳 " + v.exampleVi) : "🇻🇳 (Đang ẩn nghĩa tiếng Việt)";
        }
        else
        {
            borderExSection.Visibility = Visibility.Collapsed;
        }

        if (!string.IsNullOrEmpty(v.note))
        {
            borderNoteSection.Visibility = Visibility.Visible;
            txtDetailNote.Text = v.note;
        }
        else
        {
            borderNoteSection.Visibility = Visibility.Collapsed;
        }
    }

    private void UpdateDetailInspectorActions()
    {
        if (selectedDisplay == null) return;

        bool isFav = selectedDisplay.IsFavorite;
        bool isMastered = selectedDisplay.IsMastered;

        btnDetailFav.Content = isFav ? "⭐ Đã yêu thích" : "☆ Thêm yêu thích";
        btnDetailFav.Background = isFav ? BrushAmberBg : BrushSubtle;
        btnDetailFav.Foreground = isFav ? BrushAmber : BrushSlate;

        btnDetailMastered.Content = isMastered ? "✓ Đã thuộc từ này" : "○ Đánh dấu đã thuộc";
        btnDetailMastered.Background = isMastered ? BrushGreenBg : BrushSubtle;
        btnDetailMastered.Foreground = isMastered ? BrushGreenDark : BrushSlate;
    }

    private void SendAiMessage(string query)
    {
        AppendUserBubble(query);
        string response = GenerateAIAnswer(query);
        AppendAiBubble(response);
        scrollChat.ScrollToBottom();
    }

    private void AppendUserBubble(string text)
    {
        Border bubble = new Border
        {
            Background = BrushPrimary,
            CornerRadius = new CornerRadius(16, 16, 2, 16),
            Padding = new Thickness(14, 10, 14, 10),
            Margin = new Thickness(80, 0, 0, 10),
            HorizontalAlignment = HorizontalAlignment.Right,
            Child = new TextBlock
            {
                Text = text,
                Foreground = Brushes.White,
                FontSize = 13,
                TextWrapping = TextWrapping.Wrap
            }
        };
        panelChatMessages.Children.Add(bubble);
    }

    private void AppendAiBubble(string text)
    {
        Border card = new Border
        {
            Background = Brushes.White,
            CornerRadius = new CornerRadius(16, 16, 16, 2),
            BorderBrush = BrushBorder,
            BorderThickness = new Thickness(1),
            Padding = new Thickness(16, 12, 16, 12),
            Margin = new Thickness(0, 0, 80, 12),
            HorizontalAlignment = HorizontalAlignment.Left
        };

        StackPanel sp = new StackPanel();
        sp.Children.Add(new TextBlock
        {
            Text = "🤖 AI Trợ Lý Tiếng Nhật",
            Foreground = BrushPrimary,
            FontWeight = FontWeights.Bold,
            FontSize = 12,
            Margin = new Thickness(0, 0, 0, 6)
        });

        sp.Children.Add(new TextBlock
        {
            Text = text,
            Foreground = BrushChatText,
            FontSize = 13,
            LineHeight = 20,
            TextWrapping = TextWrapping.Wrap
        });

        card.Child = sp;
        panelChatMessages.Children.Add(card);
    }

    private string GenerateAIAnswer(string query)
    {
        string qNorm = RemoveDiacritics(query);
        string qRomaji = NormalizeRomaji(qNorm);

        if ((qRomaji.Contains("kyoshi") || qRomaji.Contains("kyoushi") || query.Contains("教師")) &&
            (qRomaji.Contains("sensei") || query.Contains("先生")))
        {
            return "⚖️ PHÂN BIỆT 教師 (Kyoushi) VÀ 先生 (Sensei):\n\n" +
                   "1. 教師 (きょうし - Bài 30):\n" +
                   "   • Là danh từ chỉ NGHỀ NGHIỆP.\n" +
                   "   • Dùng khi TỰ XƯNG NGHỀ CỦA MÌNH (Ví dụ: '私は日本語の教師です' - Tôi là giáo viên tiếng Nhật).\n" +
                   "   • Tuyệt đối KHÔNG dùng để gọi người khác (Không gọi 'Tanaka Kyoushi').\n\n" +
                   "2. 先生 (せんせい - Bài 1):\n" +
                   "   • Là DANH XƯNG TÔN KÍNH dành cho thầy cô, bác sĩ, giáo sư, luật sư.\n" +
                   "   • Dùng khi GỌI HOẶC NÓI VỀ NGƯỜI KHÁC (Ví dụ: '田中先生' - Thầy Tanaka).\n" +
                   "   • Tuyệt đối KHÔNG tự xưng mình là Sensei.";
        }

        if ((qRomaji.Contains("kensetsu") || query.Contains("建設")) &&
            (qRomaji.Contains("kenchiku") || query.Contains("建築")))
        {
            return "⚖️ PHÂN BIỆT 建設 (Kensetsu) VÀ 建築 (Kenchiku) [Bài 19]:\n\n" +
                   "1. 建設 (けんせつ - KIẾN THIẾT):\n" +
                   "   • Xây dựng các CÔNG TRÌNH CƠ SỞ HẠ TẦNG QUY MÔ LỚN: đường xá (道路), sân bay (空港), nhà xưởng / nhà máy (工場), đập thủy điện.\n" +
                   "   • Ví dụ: 道路の建設 (Xây dựng đường xá).\n\n" +
                   "2. 建築 (けんちく - KIẾN TRÚC):\n" +
                   "   • Xây dựng các CÔNG TRÌNH NHÀ CỬA, KIẾN TRÚC: tòa nhà (ビル), nhà ở (住宅), bảo tàng.\n" +
                   "   • Ví dụ: ビルの建築 (Xây dựng tòa nhà cao tầng).";
        }

        if ((qRomaji.Contains("genryo") || query.Contains("原料")) &&
            (qRomaji.Contains("zairyo") || query.Contains("材料")))
        {
            return "⚖️ PHÂN BIỆT 原料 (Genryou) VÀ 材料 (Zairyou) [Bài 19]:\n\n" +
                   "1. 原料 (げんりょう - NGUYÊN LIỆU):\n" +
                   "   • Chất liệu ban đầu BỊ BIẾN ĐỔI BẢN CHẤT HÓA HỌC sau khi tạo ra sản phẩm.\n" +
                   "   • Ví dụ: Dầu mỏ làm chất dẻo, lúa mạch làm bia.\n\n" +
                   "2. 材料 (ざいりょう - TÀI LIỆU/VẬT LIỆU):\n" +
                   "   • Vật liệu VẪN GIỮ NGUYÊN HÌNH THÁI VẬT LÝ sau khi gia công.\n" +
                   "   • Ví dụ: Gỗ làm bàn ghế, da làm túi xách, thép làm khung xe.";
        }

        if ((qRomaji.Contains("tennen") || query.Contains("天然")) &&
            (qRomaji.Contains("jinko") || query.Contains("人工")))
        {
            return "⚖️ PHÂN BIỆT 天然 (Tennen) VÀ 人工 (Jinkou) [Bài 21]:\n\n" +
                   "1. 天然 (てんねん - THIÊN NHIÊN): Thuộc về thiên nhiên, tự nhiên có sẵn (天然ガス - Khí thiên nhiên).\n" +
                   "2. 人工 (じんこう - NHÂN TẠO): Do con người chế tạo ra (人工衛星 - Vệ tinh nhân tạo).";
        }

        if ((qRomaji.Contains("tokai") || query.Contains("都会")) &&
            (qRomaji.Contains("inaka") || query.Contains("田舎")))
        {
            return "⚖️ PHÂN BIỆT 都会 (Tokai) VÀ 田舎 (Inaka) [Bài 18]:\n\n" +
                   "1. 都会 (とかい - ĐÔ HỘI): Đô thị phồn hoa, thành phố lớn sầm uất.\n" +
                   "2. 田舎 (いなか - ĐIỀN XÁ): Vùng quê nông thôn, yên tĩnh, xa thành thị.";
        }

        if ((qRomaji.Contains("tsuyaku") || query.Contains("通訳")) &&
            (qRomaji.Contains("honyaku") || query.Contains("翻訳")))
        {
            return "⚖️ PHÂN BIỆT 通訳 (Tsuuyaku) VÀ 翻訳 (Honyaku) [Bài 27]:\n\n" +
                   "1. 通訳 (つうやく - THÔNG DỊCH): Phiên dịch NÓI trực tiếp (hội nghị, đàm phán).\n" +
                   "2. 翻訳 (ほんやく - PHIÊN DỊCH): Biên dịch VIẾT tài liệu, sách báo, hợp đồng.";
        }

        if ((qRomaji.Contains("senpai") || query.Contains("先輩")) &&
            (qRomaji.Contains("kohai") || query.Contains("後輩")))
        {
            return "⚖️ PHÂN BIỆT 先輩 (Senpai) VÀ 後輩 (Kouhai) [Bài 29]:\n\n" +
                   "1. 先輩 (せんぱい - TIỀN BỐI): Đàn anh, người vào trường / vào công ty trước mình.\n" +
                   "2. 後輩 (こうはい - HẬU BỐI): Đàn em, người vào sau mình.";
        }

        System.Text.RegularExpressions.Match lMatch = System.Text.RegularExpressions.Regex.Match(qNorm, @"bai\s*(\d+)");
        if (lMatch.Success)
        {
            int lNum = 0;
            if (int.TryParse(lMatch.Groups[1].Value, out lNum))
            {
                var words = allVocabs.FindAll(x => x.lesson == lNum);
                if (words.Count > 0)
                {
                    StringBuilder sb = new StringBuilder();
                    sb.AppendLine(string.Format("📚 DANH SÁCH BÀI {0}: {1} ({2} từ vựng):", lNum, words[0].lessonTitle ?? "", words.Count));
                    sb.AppendLine("─────────────────────────────────────");
                    int i = 1;
                    foreach (var w in words)
                    {
                        string hv = !string.IsNullOrEmpty(w.hanviet) ? "[" + w.hanviet + "] " : "";
                        sb.AppendLine(string.Format("{0}. {1} ({2}) {3}👉 {4}", i++, w.kanji, w.hiragana, hv, w.meaning));
                        if (i > 35) { sb.AppendLine(string.Format("...(và còn {0} từ khác trong tab Tra cứu)", words.Count - 35)); break; }
                    }
                    return sb.ToString();
                }
            }
        }

        VocabDisplayItem bestWord = null;
        int bestScore = 0;

        for (int i = 0; i < allDisplayVocabs.Count; i++)
        {
            var d = allDisplayVocabs[i];
            int score = 0;

            if (d.SearchKanji.Length > 0 && query.Contains(d.SearchKanji))
            {
                score = 100 + d.SearchKanji.Length * 5;
            }
            else if (d.SearchHira.Length > 0 && query.Contains(d.SearchHira))
            {
                score = 80 + d.SearchHira.Length * 3;
            }
            else if (d.SearchRomajiNorms != null)
            {
                for (int r = 0; r < d.SearchRomajiNorms.Length; r++)
                {
                    string rNorm = d.SearchRomajiNorms[r];
                    if (rNorm.Length >= 3 && qRomaji.Contains(rNorm))
                    {
                        int s = 60 + rNorm.Length * 2;
                        if (s > score) score = s;
                    }
                }
            }

            if (score == 0 && d.SearchMeaningNorm.Length > 0)
            {
                string[] parts = d.SearchMeaningNorm.Split(new char[] { ',', ';', '/', '(', ')' }, StringSplitOptions.RemoveEmptyEntries);
                foreach (string part in parts)
                {
                    string p = part.Trim();
                    if (p.Length >= 4 && qNorm.Contains(p))
                    {
                        int s = 40 + p.Length;
                        if (s > score) score = s;
                    }
                }
            }

            if (score > bestScore)
            {
                bestScore = score;
                bestWord = d;
            }
        }

        if (bestWord != null)
        {
            var w = bestWord.Item;
            StringBuilder sb = new StringBuilder();
            sb.AppendLine("📌 TÌM THẤY TỪ VỰNG:");
            sb.AppendLine(string.Format("• Vị trí bài học: Bài {0} ({1})", w.lesson, w.lessonTitle ?? "Giáo trình"));
            sb.AppendLine(string.Format("• Chữ Hán (Kanji): {0}", w.kanji));
            sb.AppendLine(string.Format("• Cách đọc (Hiragana): {0}", w.hiragana));
            sb.AppendLine(string.Format("• Phiên âm Romaji: {0}", w.romaji));
            if (!string.IsNullOrEmpty(w.hanviet)) sb.AppendLine(string.Format("• Âm Hán Việt: {0}", w.hanviet));
            sb.AppendLine(string.Format("• Ý nghĩa tiếng Việt: {0}", w.meaning));

            if (!string.IsNullOrEmpty(w.exampleJp))
            {
                sb.AppendLine("\n📖 Ví dụ minh họa thực tế:");
                sb.AppendLine("  🇯🇵 " + w.exampleJp);
                sb.AppendLine("  🇻🇳 " + w.exampleVi);
            }
            if (!string.IsNullOrEmpty(w.note))
            {
                sb.AppendLine("\n💡 Điểm lưu ý ngữ cảnh:");
                sb.AppendLine("  " + w.note);
            }
            return sb.ToString();
        }

        return "🤖 Tôi chưa tìm thấy từ bạn yêu cầu. Bạn có thể thử gõ câu hỏi như:\n" +
               "• 'Từ Kyoshi ở bài nào?'\n" +
               "• 'Từ 首相 nghĩa là gì?'\n" +
               "• 'Bài 19 có những từ gì?'\n" +
               "• 'Phân biệt 建設 và 建築'\n" +
               "• 'Phân biệt 原料 và 材料'";
    }

    private void InitFlashcards(int shuffleOverride)
    {
        int selectedLesson = GetLessonFromComboBox(cbFlashcardLesson);
        int filterMode = cbFlashcardFilter.SelectedIndex;

        flashcardList = allDisplayVocabs.FindAll(d =>
        {
            if (selectedLesson != -1 && d.Lesson != selectedLesson) return false;
            if (filterMode == 1 && d.IsMastered) return false;
            if (filterMode == 2 && !d.IsFavorite) return false;
            return true;
        });

        bool wantShuffle = (shuffleOverride == 1);
        if (wantShuffle && flashcardList.Count > 1)
        {
            ShuffleList(flashcardList);
            isFlashcardShuffled = true;
        }
        else
        {
            isFlashcardShuffled = false;
        }

        flashcardIndex = 0;
        isCardFlipped = false;
        UpdateShuffleStatusUI();
        ShowCurrentFlashcard();
        UpdateStatsUI();
    }

    private void ShuffleFlashcards()
    {
        if (flashcardList.Count <= 1) return;
        ShuffleList(flashcardList);
        isFlashcardShuffled = true;
        flashcardIndex = 0;
        isCardFlipped = false;
        UpdateShuffleStatusUI();
        ShowCurrentFlashcard();
    }

    private void ShowCurrentFlashcard()
    {
        if (flashcardList.Count == 0)
        {
            txtCardCounter.Text = "0 / 0";
            txtCardMainText.Text = "Không có từ vựng";
            txtCardSubText.Text = "";
            txtCardExtraText.Text = "";
            return;
        }

        txtCardCounter.Text = string.Format("{0} / {1}", flashcardIndex + 1, flashcardList.Count);
        var v = flashcardList[flashcardIndex].Item;

        txtCardLesson.Text = string.Format("Bài {0} ({1})", v.lesson, v.lessonTitle ?? "Giáo trình");

        string hvFrontText = (ShowHanViet && !string.IsNullOrEmpty(v.hanviet)) ? ("[Hán Việt: " + v.hanviet + "]") : "";

        if (flashcardDirection == 1)
        {
            // MODE: VIỆT -> NHẬT
            if (!isCardFlipped)
            {
                txtCardHint.Text = "Chiều Việt → Nhật • Chạm để xem từ tiếng Nhật ↻";
                txtCardSubText.Text = "🇻🇳  Nghĩa tiếng Việt (Nhớ lại từ tiếng Nhật tương ứng)";
                txtCardSubText.Foreground = BrushMuted;
                txtCardMainText.FontSize = 32;
                txtCardMainText.Text = string.IsNullOrEmpty(v.meaning) ? "(Chưa có nghĩa)" : v.meaning;
                txtCardMainText.Foreground = BrushPrimary;
                txtCardExtraText.Text = hvFrontText;
                txtCardExtraText.Foreground = BrushAmberText;
            }
            else
            {
                txtCardHint.Text = "Đáp án tiếng Nhật • Chạm để quay lại ↺";
                string furiStr = ShowFurigana ? (v.hiragana ?? "") : "";
                if (ShowFurigana && !string.IsNullOrEmpty(v.romaji)) furiStr += "  [" + v.romaji + "]";
                if (!ShowKanji && ShowFurigana) furiStr = v.romaji ?? "";

                txtCardSubText.Text = furiStr;
                txtCardSubText.Foreground = BrushIndigoLight;
                txtCardMainText.FontSize = 48;
                txtCardMainText.Text = ShowKanji ? (v.kanji ?? "") : (v.hiragana ?? (v.kanji ?? ""));
                if (!ShowKanji && !ShowFurigana) txtCardMainText.Text = v.kanji ?? "";
                txtCardMainText.Foreground = BrushDarkText;

                string exAns = "";
                if (!string.IsNullOrEmpty(hvFrontText)) exAns += hvFrontText;
                if (!string.IsNullOrEmpty(v.exampleJp))
                {
                    exAns += (string.IsNullOrEmpty(exAns) ? "" : "\n") + "📖 " + v.exampleJp;
                    if (ShowMeaning && !string.IsNullOrEmpty(v.exampleVi)) exAns += " — " + v.exampleVi;
                }
                txtCardExtraText.Text = exAns;
                txtCardExtraText.Foreground = BrushSlate;
            }
            UpdateFlashcardFavButton();
            return;
        }

        // MODE: NHẬT -> VIỆT (Mặc định)
        if (!isCardFlipped)
        {
            txtCardHint.Text = "Chiều Nhật → Việt • Chạm để lật xem nghĩa ↻ (Space / Enter)";
            if (!ShowKanji && !ShowFurigana && ShowMeaning)
            {
                txtCardSubText.Text = "(Nhớ lại từ tiếng Nhật tương ứng)";
                txtCardSubText.Foreground = BrushMuted;
                txtCardMainText.FontSize = 32;
                txtCardMainText.Text = v.meaning ?? "";
                txtCardMainText.Foreground = BrushPrimary;
                txtCardExtraText.Text = hvFrontText;
                txtCardExtraText.Foreground = BrushAmberText;
            }
            else if (!ShowKanji && !ShowFurigana && !ShowMeaning && ShowHanViet)
            {
                txtCardSubText.Text = "(Đoán từ vựng từ âm Hán Việt)";
                txtCardSubText.Foreground = BrushMuted;
                txtCardMainText.FontSize = 36;
                txtCardMainText.Text = string.IsNullOrEmpty(v.hanviet) ? "(Không có Hán Việt)" : v.hanviet;
                txtCardMainText.Foreground = BrushAmberText;
                txtCardExtraText.Text = "";
            }
            else if (!ShowKanji && !ShowFurigana && !ShowMeaning && !ShowHanViet)
            {
                txtCardSubText.Text = "";
                txtCardMainText.FontSize = 32;
                txtCardMainText.Text = "••• Đang ẩn";
                txtCardMainText.Foreground = BrushMuted;
                txtCardExtraText.Text = "Hãy bật Furigana, Kanji, Nghĩa hoặc Hán Việt ở thanh trên";
                txtCardExtraText.Foreground = BrushMuted;
            }
            else
            {
                txtCardSubText.Text = ShowFurigana ? (v.hiragana ?? "") : "";
                txtCardSubText.Foreground = BrushIndigoLight;
                txtCardMainText.FontSize = 52;
                txtCardMainText.Text = ShowKanji ? (v.kanji ?? "") : (v.hiragana ?? "");
                if (!ShowKanji && ShowFurigana) txtCardSubText.Text = v.romaji ?? "";
                txtCardMainText.Foreground = BrushDarkText;
                txtCardExtraText.Text = hvFrontText;
                txtCardExtraText.Foreground = BrushAmberText;
            }
        }
        else
        {
            txtCardHint.Text = "Chạm để lật lại mặt trước ↺ (hoặc phím Space / Enter)";
            string sub = "";
            if (ShowKanji && ShowFurigana) sub = (v.kanji ?? "") + " (" + (v.hiragana ?? "") + ")";
            else if (ShowKanji) sub = v.kanji ?? "";
            else if (ShowFurigana) sub = v.hiragana ?? "";
            if (ShowHanViet && !string.IsNullOrEmpty(v.hanviet))
            {
                sub = string.IsNullOrEmpty(sub) ? ("[" + v.hanviet + "]") : (sub + " • [" + v.hanviet + "]");
            }
            txtCardSubText.Text = sub;
            txtCardSubText.Foreground = BrushMuted;
            txtCardMainText.FontSize = 34;
            txtCardMainText.Text = ShowMeaning ? (v.meaning ?? "") : "••• Đang ẩn nghĩa";
            txtCardMainText.Foreground = ShowMeaning ? BrushPrimary : BrushMuted;
            txtCardExtraText.Text = (ShowMeaning && !string.IsNullOrEmpty(v.exampleVi)) ? ("💡 " + v.exampleVi) : (string.IsNullOrEmpty(v.exampleJp) ? "" : "🇯🇵 " + v.exampleJp);
            txtCardExtraText.Foreground = BrushSlate;
        }

        UpdateFlashcardFavButton();
    }

    private void UpdateFlashcardFavButton()
    {
        if (flashcardList.Count == 0) return;
        bool isFav = flashcardList[flashcardIndex].IsFavorite;
        btnCardFav.Content = isFav ? "⭐ Đã thích" : "☆ Yêu thích";
        btnCardFav.Background = isFav ? BrushAmberBg : BrushSubtle;
        btnCardFav.Foreground = isFav ? BrushAmber : BrushSlate;
    }

    private void FlipCurrentFlashcard()
    {
        if (flashcardList.Count == 0) return;
        isCardFlipped = !isCardFlipped;
        ShowCurrentFlashcard();
    }

    private void PrevFlashcard()
    {
        if (flashcardList.Count == 0) return;
        flashcardIndex = (flashcardIndex > 0) ? flashcardIndex - 1 : flashcardList.Count - 1;
        isCardFlipped = false;
        ShowCurrentFlashcard();
    }

    private void NextFlashcard()
    {
        if (flashcardList.Count == 0) return;
        flashcardIndex = (flashcardIndex < flashcardList.Count - 1) ? flashcardIndex + 1 : 0;
        isCardFlipped = false;
        ShowCurrentFlashcard();
    }

    private void RefreshCourseHub()
    {
        if (!isHubDirty && panelLessonCards.Children.Count > 0) return;
        isHubDirty = false;

        panelLessonCards.Children.Clear();

        int total = allVocabs.Count;
        int mCount = masteredIds.Count;
        int favCount = favoriteIds.Count;
        int pct = total > 0 ? (mCount * 100 / total) : 0;

        txtHubMasteredSummary.Text = string.Format("Đã thuộc: {0} / {1} từ ({2}%)", mCount, total, pct);
        pbHubOverall.Maximum = total;
        pbHubOverall.Value = mCount;

        txtHubTotalWords.Text = total.ToString();
        txtHubTotalLessons.Text = "14 bài";
        txtHubMasteredWords.Text = mCount.ToString();
        txtHubUnlearnedWords.Text = (total - mCount).ToString();
        txtHubFavWords.Text = favCount.ToString();

        SortedDictionary<int, List<VocabItem>> lessonGroups = new SortedDictionary<int, List<VocabItem>>();
        foreach (var v in allVocabs)
        {
            if (!lessonGroups.ContainsKey(v.lesson)) lessonGroups[v.lesson] = new List<VocabItem>();
            lessonGroups[v.lesson].Add(v);
        }

        var btnStyle = new Style(typeof(Border)) { Setters = { new Setter(Border.CornerRadiusProperty, new CornerRadius(6)) } };
        var greenFill = Freeze(16, 185, 129);

        foreach (var kvp in lessonGroups)
        {
            int lNum = kvp.Key;
            var words = kvp.Value;
            int lTotal = words.Count;
            int lMastered = 0;
            foreach (var w in words) if (masteredIds.Contains(w.id)) lMastered++;
            int lPct = lTotal > 0 ? (lMastered * 100 / lTotal) : 0;
            string title = (words.Count > 0 && !string.IsNullOrEmpty(words[0].lessonTitle)) ? words[0].lessonTitle : ("Bài " + lNum);

            Border card = new Border
            {
                Width = 275,
                Background = BrushChatBg,
                CornerRadius = new CornerRadius(14),
                BorderBrush = BrushBorder,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(14),
                Margin = new Thickness(0, 0, 14, 14)
            };

            StackPanel sp = new StackPanel();

            Grid gTop = new Grid();
            gTop.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            gTop.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            Border bBadge = new Border
            {
                Background = BrushIndigoSoft,
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(8, 2, 8, 2),
                HorizontalAlignment = HorizontalAlignment.Left,
                Child = new TextBlock { Text = "Bài " + lNum, Foreground = BrushPrimary, FontWeight = FontWeights.Bold, FontSize = 11 }
            };
            Grid.SetColumn(bBadge, 0);
            gTop.Children.Add(bBadge);

            TextBlock txtPct = new TextBlock
            {
                Text = string.Format("{0}%", lPct),
                Foreground = (lPct >= 80) ? BrushGreen : BrushPrimary,
                FontWeight = FontWeights.Bold,
                FontSize = 12
            };
            Grid.SetColumn(txtPct, 1);
            gTop.Children.Add(txtPct);

            sp.Children.Add(gTop);

            sp.Children.Add(new TextBlock
            {
                Text = title,
                Foreground = BrushDarkText,
                FontSize = 13,
                FontWeight = FontWeights.Bold,
                Margin = new Thickness(0, 8, 0, 4),
                TextWrapping = TextWrapping.Wrap
            });

            sp.Children.Add(new TextBlock
            {
                Text = string.Format("{0} từ vựng • Đã thuộc: {1}/{2}", lTotal, lMastered, lTotal),
                Foreground = BrushMuted,
                FontSize = 11,
                Margin = new Thickness(0, 0, 0, 8)
            });

            sp.Children.Add(new ProgressBar
            {
                Height = 6,
                Background = BrushBorder,
                Foreground = (lPct >= 80) ? greenFill : BrushIndigoLight,
                BorderThickness = new Thickness(0),
                Maximum = lTotal,
                Value = lMastered,
                Margin = new Thickness(0, 0, 0, 10)
            });

            StackPanel spBtns = new StackPanel { Orientation = Orientation.Horizontal };
            Button btnView = new Button
            {
                Content = "🔍 Xem từ",
                Height = 28,
                Padding = new Thickness(10, 0, 10, 0),
                Margin = new Thickness(0, 0, 6, 0),
                Background = BrushIndigoSoft,
                Foreground = BrushPrimary,
                FontSize = 11,
                BorderThickness = new Thickness(0)
            };
            btnView.Resources.Add(typeof(Border), btnStyle);
            int capturedLesson = lNum;
            btnView.Click += (s, e) =>
            {
                SwitchTab(0);
                for (int i = 0; i < cbLessonFilter.Items.Count; i++)
                {
                    if (cbLessonFilter.Items[i].ToString().StartsWith("Bài " + capturedLesson + " "))
                    {
                        cbLessonFilter.SelectedIndex = i;
                        break;
                    }
                }
            };
            spBtns.Children.Add(btnView);

            Button btnFlash = new Button
            {
                Content = "🗂️ Ôn tuần tự",
                Height = 28,
                Padding = new Thickness(9, 0, 9, 0),
                Margin = new Thickness(0, 0, 6, 0),
                Background = BrushSubtle,
                Foreground = BrushSlate,
                FontSize = 11,
                BorderThickness = new Thickness(0)
            };
            btnFlash.Resources.Add(typeof(Border), btnStyle);
            btnFlash.Click += (s, e) => OpenFlashcardReview(capturedLesson, 0, 0);
            spBtns.Children.Add(btnFlash);

            Button btnFlashShuffle = new Button
            {
                Content = "🔀 Trộn thẻ",
                Height = 28,
                Padding = new Thickness(9, 0, 9, 0),
                Background = BrushPrimary,
                Foreground = Brushes.White,
                FontSize = 11,
                FontWeight = FontWeights.Bold,
                BorderThickness = new Thickness(0)
            };
            btnFlashShuffle.Resources.Add(typeof(Border), btnStyle);
            btnFlashShuffle.Click += (s, e) => OpenFlashcardReview(capturedLesson, 0, 1);
            spBtns.Children.Add(btnFlashShuffle);

            sp.Children.Add(spBtns);
            card.Child = sp;
            panelLessonCards.Children.Add(card);
        }
    }
}
