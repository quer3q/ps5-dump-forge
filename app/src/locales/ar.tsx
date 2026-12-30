// Arabic (Modern Standard Arabic). Typed as `Messages` (en.tsx's shape): tsc fails on a missing key.
// Terms: تتبّع / بيانات التتبّع (trace / traces), حزم / فك الحزم (pack / unpack),
// ترقيع / إلغاء الترقيع (patch / unpatch), بيئة التشغيل (runtime).

import { dotted, num, plural } from "../i18n";
import type { Messages } from "./en";

const INST_PKGS = (n: number) =>
  plural(n, { zero: `${num(n)} حزمة`, one: "حزمة واحدة", two: "حزمتان", few: `${num(n)} حزم`, many: `${num(n)} حزمة`, other: `${num(n)} حزمة` });

/** A runtime value (path, file or folder name, URL, backend text) isolated left-to-right (LRI…PDI)
 * from the Arabic around it: a path stays in its order even when a folder name is Arabic. */
const iso = (v: string) => `\u2066${v}\u2069`;


/** A noun's forms after a count: one and two stand alone (ملف واحد, ملفان), 3–10 take the
 * plural, 11–99 the singular accusative, 100 and up the singular. */
type Noun = { one: string; two: string; few: string; many: string; other: string };

/** A count and its noun as one phrase, in every Arabic plural category. */
const count = (n: number, w: Noun): string =>
  plural(n, {
    zero: `${num(n)} ${w.few}`,
    one: w.one,
    two: w.two,
    few: `${num(n)} ${w.few}`,
    many: `${num(n)} ${w.many}`,
    other: `${num(n)} ${w.other}`,
  });

const FILES: Noun = { one: "ملف واحد", two: "ملفان", few: "ملفات", many: "ملفًا", other: "ملف" };
/** After a preposition or as an object. */
const FILES_GEN: Noun = { ...FILES, two: "ملفين" };
const CHECKS: Noun = { one: "اختبار واحد", two: "اختباران", few: "اختبارات", many: "اختبارًا", other: "اختبار" };
const FOLDERS: Noun = { one: "مجلد واحد", two: "مجلدان", few: "مجلدات", many: "مجلدًا", other: "مجلد" };
const ITEMS: Noun = { one: "عنصر واحد", two: "عنصران", few: "عناصر", many: "عنصرًا", other: "عنصر" };
const DEVICES: Noun = { one: "جهاز واحد", two: "جهازان", few: "أجهزة", many: "جهازًا", other: "جهاز" };
/** After منذ ("ago"), in the genitive. */
const MINUTES: Noun = { one: "دقيقة", two: "دقيقتين", few: "دقائق", many: "دقيقةً", other: "دقيقة" };
const HOURS: Noun = { one: "ساعة", two: "ساعتين", few: "ساعات", many: "ساعةً", other: "ساعة" };
const DAYS: Noun = { one: "يوم", two: "يومين", few: "أيام", many: "يومًا", other: "يوم" };
const RESULTS: Noun = { one: "نتيجة واحدة", two: "نتيجتان", few: "نتائج", many: "نتيجةً", other: "نتيجة" };
const LINES: Noun = { one: "سطر واحد", two: "سطران", few: "أسطر", many: "سطرًا", other: "سطر" };
const BACKPORT_LIBS: Noun = {
  one: "مكتبة باكبورت واحدة",
  two: "مكتبتَي باكبورت",
  few: "مكتبات باكبورت",
  many: "مكتبة باكبورت",
  other: "مكتبة باكبورت",
};

const PKGS: Noun = { one: "حزمة واحدة", two: "حزمتان", few: "حزم", many: "حزمةً", other: "حزمة" };
const EDITS: Noun = { one: "تعديل واحد", two: "تعديلان", few: "تعديلات", many: "تعديلًا", other: "تعديل" };
const ISSUES: Noun = { one: "مشكلة واحدة", two: "مشكلتان", few: "مشكلات", many: "مشكلةً", other: "مشكلة" };
const LANGS: Noun = { one: "لغة واحدة", two: "لغتان", few: "لغات", many: "لغةً", other: "لغة" };
const CHANGES_ACC: Noun = { one: "تغيير واحد", two: "تغييرين", few: "تغييرات", many: "تغييرًا", other: "تغيير" };

const ar: Messages = {
  // App.tsx
  app: {
    screens: "الأقسام",
    active: (n) => `، النشطة: ${num(n)}`,
    failedUnseen: (n) => `، الفاشلة: ${num(n)}`,
    doneUnseen: (n) => `، المكتملة: ${num(n)}`,
    jobDone: (name) => `اكتملت مهمة ${iso(name)}`,
    jobFailed: (name) => `فشلت مهمة ${iso(name)}`,
    edit: "تحرير",
    workbench: "منضدة العمل",
    storage: "التخزين",
    connect: "الاتصال",
    disconnected: "غير متصل",
    connected: (n: number) => count(n, DEVICES),
    offline: "غير متصل، جارٍ إعادة المحاولة…",
    stop: "إيقاف",
    stillRunning: (n) =>
      plural(n, {
        zero: `لا تزال ${num(n)} مهام قيد التشغيل`,
        one: "لا تزال مهمة قيد التشغيل",
        two: "لا تزال مهمتان قيد التشغيل",
        few: `لا تزال ${num(n)} مهام قيد التشغيل`,
        many: `لا تزال ${num(n)} مهمةً قيد التشغيل`,
        other: `لا تزال ${num(n)} مهمة قيد التشغيل`,
      }),
    job: (id) => `المهمة ${id}`,
    quitNote: (web, n) =>
      n === 1
        ? web
          ? "سيؤدي إيقاف Dump Forge إلى إيقاف المهمة وحذف ناتجها غير المكتمل."
          : "سيؤدي الخروج إلى إيقاف المهمة وحذف ناتجها غير المكتمل."
        : web
          ? "سيؤدي إيقاف Dump Forge إلى إيقاف المهام وحذف نواتجها غير المكتملة."
          : "سيؤدي الخروج إلى إيقاف المهام وحذف نواتجها غير المكتملة.",
    keepRunning: "متابعة التشغيل",
    stopAndQuit: (n) => (n === 1 ? "إيقاف المهمة والخروج" : "إيقاف المهام والخروج"),
    stoppingJobs: "جارٍ إيقاف المهام والتنظيف…",
    stoppingForge: "جارٍ إيقاف Dump Forge…",
    quitting: "جارٍ إنهاء PS5 Dump Forge…",
    couldntStop: "تعذّر إيقاف Dump Forge",
    close: "إغلاق",
    tryAgain: "إعادة المحاولة",
    stopped: "توقّف Dump Forge",
    startAgain: (ps5) => (ps5 ? "للمتابعة، افتح لوحة Dump Forge على PS5 مرة أخرى." : "للمتابعة، شغّل أمر ⁦ps5-dump-forge serve⁩ نفسه مرة أخرى."),
    confirmStop: (web: boolean) => (web ? "إيقاف Dump Forge؟" : "إنهاء PS5 Dump Forge؟"),
    stopNote: (web, ps5) => (!web ? "لا توجد مهمة قيد التشغيل." : ps5 ? "لتشغيله مرة أخرى، افتح لوحة Dump Forge على PS5." : "لتشغيله مرة أخرى، شغّل أمر ⁦ps5-dump-forge serve⁩ نفسه من جديد."),
    peerBusy: "جهاز مقترن يقرأ ملفات أو يكتبها على هذا الكمبيوتر. الخروج يوقف عملية النقل الخاصة به.",
    quit: "إنهاء",
    github: (name) => `${iso(name)} على GitHub`,
    queued: "في الانتظار",
    progress: (percent, left) => `اكتمل ${percent}%${left ? `، المتبقي ${left}` : ""}`,
  },
  // build/ (Build's convert settings and checks)
  convert: {
    targetFormat: "الصيغة",
    alreadyFolder: "المصدر مجلد بالفعل",
    patchBlocked: "لا يمكن البناء: هذه حزمة تصحيح لا تحتوي إلا على ما غيّره التحديث. افتحها في «تحرير» لاستخراج ملفاتها.",
    openInEdit: "فتح في «تحرير»",
    noContentId: "لا يمكن البناء بصيغة FPKG: لا يحتوي ⁦param.json⁩ لهذه اللعبة على Content ID، وهو ما تحتاجه الحزمة.",
    blocked: (first, more) =>
      `لا يمكن البناء: ${iso(first)}${more > 0 ? ` (بالإضافة إلى ${count(more, { one: "ملاحظة أخرى", two: "ملاحظتين أخريين", few: "ملاحظات أخرى", many: "ملاحظةً أخرى", other: "ملاحظة أخرى" })}، راجع «المصدر»)` : ""}.`,
    amprIndex: (state: "stale" | "damaged" | "missing") =>
      `${state === "stale" ? "لا يطابق ⁦ampr_emu.index⁩ ملفات هذه اللعبة" : state === "damaged" ? "تتعذّر قراءة ⁦ampr_emu.index⁩" : "لا يوجد ⁦ampr_emu.index⁩ في هذه اللعبة"}: سيكتب التحويل فهرسًا جديدًا.`,
    removeBackport: "إزالة الباكبورت",
    removeHint: (libs, emulators, other) =>
      `يستبعد من ⁦fakelib/⁩ ${count(libs, { one: "مكتبة باكبورت واحدة", two: "مكتبتَي باكبورت", few: "مكتبات باكبورت", many: "مكتبة باكبورت", other: "مكتبة باكبورت" })}` +
      (emulators.length === 0
        ? other
          ? "؛ وتبقى مكتبات homebrew الأخرى."
          : "."
        : `؛ وتبقى المحاكيات (${emulators.join("، ")})${other ? " ومكتبات homebrew الأخرى" : ""}.`),
    cantRemove: (why) => `تعذّرت إزالة الباكبورت: ${iso(why)}`,
    build: "بناء",
    likelyFail: (fmt) => (
      <>
        من المرجّح أن يفشل البناء بصيغة <b>{fmt}</b>: فهي ترفض أسماء ملفات مدرجة في «المصدر».
      </>
    ),
    collides: "هناك مهمة تكتب هذا الملف بالفعل: ستفشل إعادة «بناء». اختر اسمًا آخر.",
    already: (fmt) => (
      <>
        يجري بالفعل بناء هذه اللعبة بصيغة <b>{fmt}</b>؛ إعادة «بناء» تُنشئ نسخة ثانية.
      </>
    ),
  },
  // Formats.tsx
  formats: {
    language: "اللغة",
    system: "لغة النظام",
    notifications: "الإشعار عند اكتمال المهمة",
    notificationsHint: "يظهر على الجهاز عند انتهاء مهمة بناء أو حزم أو نقل ملفات.",
    notificationsFailed: "تعذّر تغيير الإشعارات.",
  },
  // Edit.tsx
  edit: {
    details: "التفاصيل",
    deleting: "جارٍ حذف المصدر",
    delete: "حذف المصدر",
    deleted: "تم الحذف:",
    filter: "تصفية حسب المسار",
    filterLabel: "تصفية الملفات حسب المسار",
    firstOf: (max, n) => `أول ${num(max)} من ${num(n)}`,
    fileCount: (n) => count(n, FILES),
    noMatch: (f) => `لا توجد ملفات تطابق «${iso(f)}».`,
    noListing: "عرض قائمة ملفات الأرشيف غير مدعوم.",
    noParam: "لا يوجد ⁦sce_sys/param.json⁩.",
    reader: "القارئ",
    leftovers: "ملفات ومجلدات متبقية",
    found: (n) =>
      plural(n, {
        zero: `عُثر على ${num(n)}`,
        one: "عُثر على عنصر واحد",
        two: "عُثر على عنصرين",
        few: `عُثر على ${num(n)} عناصر`,
        many: `عُثر على ${num(n)} عنصرًا`,
        other: `عُثر على ${num(n)} عنصر`,
      }),
    leftoversNote: (app) =>
      `نواتج غير مكتملة، عادةً من مهام توقفت قبل انتهائها. لا تحذف إلا ما تعرفه منها، وفقط حين لا تعمل أي مهمة؛ لا يحذفها ${app} من تلقاء نفسه أبدًا.`,
    checked: (n) => `المجلدات التي فُحصت (${num(n)})`,
    facts: "معلومات اللعبة",
    explorer: "ملفات اللعبة",
    howTitle: "كيف يعمل هذا",
    how: (app) => [
      "افتح **مجلد لعبة** أو **صورتها**، ثم عدّلها كما تعدّل مجلدًا على ذاكرة USB: **أضف الملفات واستبدلها** (اسحبها إلى هنا أو استخدم «إضافة»)، **وأعد التسمية واحذف**.",
      `لا يتغير شيء **حتى تضغط «تطبيق»**: تتراكم تغييراتك هنا، ثم يكتبها ${app} مباشرةً في الصورة أو المجلد دفعة واحدة ويتحقق من النتيجة. **هذا ليس قرصًا مُركّبًا**: ${app} يسجّل تغييراتك ويطبّقها بنفسه.`,
      `حين تتسع الصورة للتغييرات **تُكتب فيها مباشرةً**؛ وحين لا تتسع (لا مساحة متبقية بداخلها، أو صيغة لا تقبلها)، يبني ${app} بجانبها صورة جديدة بتغييراتك ويضعها مكانها بعد التأكد من سلامتها. وفي الحالتين، إن فشل شيء تبقى الصورة كما كانت.`,
      "يمكن تصفّح الأرشيفات لكن لا يمكن تحريرها.",
    ],
    location: "الموقع داخل اللعبة",
    root: "اللعبة",
    up: "أعلى",
    upTip: "الصعود مجلدًا واحدًا",
    name: "الاسم",
    size: "الحجم",
    actions: "الإجراءات",
    items: (n) => count(n, ITEMS),
    inFolder: (dirs, files) => `${count(dirs, FOLDERS)}، ${count(files, FILES)}`,
    matches: (n) => count(n, RESULTS),
    emptyFolder: "هذا المجلد فارغ.",
    open: (name) => `فتح ${iso(name)}`,
    archiveNote: "يمكن تصفّح الأرشيفات لكن لا يمكن تحريرها. ابنِ منه مجلدًا أو صورة أولًا لتعديله.",
    rebuildTimePkg: (t) => `تعيد إعادة البناء ضغط اللعبة كلها: نحو ${t} بسرعة ~26 MB/s على PS5 (أسرع على الكمبيوتر). عدّل نسخة غير محزومة بدلًا من ذلك لتتجنّب ذلك.`,
    rebuildTimePs5: (t) => `تعيد إعادة البناء كتابة الصورة كلها (نحو ${t} على جهاز PS5 هذا).`,
    rebuildTimeHost: (t) => `تعيد إعادة البناء كتابة الصورة كلها (نحو ${t} على هذا الكمبيوتر).`,
    rebuildTimeAny: (t) => `تعيد إعادة البناء كتابة الصورة كلها (نحو ${t} على PS5).`,
    nasNote: "يمكن تصفح الألعاب الموجودة على NAS واستخراجها، لكن لا يمكن تعديلها. لتغييرها، ابنِها أو استخرجها إلى هذا الجهاز أولًا.",
    ps4Note: "بيانات Sony الوصفية لألعاب PS5 فقط.",
    patchNote: "هذه حزمة تصحيح: لا تحتوي إلا على ما غيّره التحديث. تظهر الملفات التي تحتويها كاملة؛ يمكن تصفحها واستخراجها، لكن لا يمكن تعديلها.",
    peerNote: "يمكن تصفح الألعاب الموجودة على Forge آخر واستخراجها، لكن لا يمكن تعديلها. لتغييرها، ابنِها أو استخرجها إلى هذا الجهاز أولًا.",
    addFiles: "إضافة ملفات",
    addFolder: "إضافة مجلد",
    pickAddFiles: "اختر ملفات لإضافتها",
    pickAddFolder: "اختر مجلدًا لإضافته",
    peerRoot: "لا يمكن إضافة جهاز كامل: اختر مجلدًا داخله.",
    renameItem: (name) => `إعادة تسمية ${iso(name)}`,
    removeItem: (name) => `حذف ${iso(name)}`,
    renameTip: "إعادة التسمية (F2)",
    removeTip: "حذف (مفتاح Delete)",
    removeTipMac: "حذف (fn+Delete)",
    extractItem: (name: string) => `استخراج ${iso(name)}`,
    extractTip: "نسخه إلى مجلد تختاره",
    extractFolder: "استخراج المجلد",
    extractFolderTip: "نسخ المجلد المعروض إلى مجلد تختاره",
    extractGameTip: "نسخ اللعبة كاملة إلى مجلد تختاره",
    extractNotOnDisk: "هذا المجلد موجود في تغييراتك المعلّقة فقط: طبّقها لاستخراجه.",
    pickExtract: "اختر مكان الاستخراج",
    extractPending: "يستخرج الملفات كما هي الآن، دون تغييراتك المعلّقة.",
    nameEmpty: "اكتب اسمًا.",
    nameBad: `لا يمكن أن يحتوي الاسم على ${iso("/")} أو ${iso("\\")}، ولا أن يكون ${iso(".")} أو ${iso("..")}`,
    nameTaken: (name) => `${iso(name)} موجود هنا بالفعل.`,
    markNew: "جديد",
    markReplaced: "مُستبدَل",
    markRenamed: "أُعيدت تسميته",
    wasAt: (path) => `كان في ${iso(path)}`,
    sizeLater: "أكثر مما أمكن سرده: يُقرأ الباقي عند تطبيق التغييرات",
    dropInto: (folder) => `أفلِت للإضافة إلى ${iso(folder)}`,
    droppedGone: (path) => `${iso(path)}: الملف المسحوب لم يعد موجودًا`,
    pending: (n) =>
      plural(n, {
        zero: `${num(n)} تغييرات لم تُطبَّق بعد`,
        one: "تغيير واحد لم يُطبَّق بعد",
        two: "تغييران لم يُطبَّقا بعد",
        few: `${num(n)} تغييرات لم تُطبَّق بعد`,
        many: `${num(n)} تغييرًا لم يُطبَّق بعد`,
        other: `${num(n)} تغيير لم يُطبَّق بعد`,
      }),
    undo: "تراجع",
    undoTip: "التراجع عن آخر إجراء بكل تغييراته",
    discard: "تجاهل الكل",
    discardTip: "نسيان كل تغيير لم يُطبَّق بعد",
    discardTitle: (n) =>
      plural(n, { one: "تجاهل تغيير واحد؟", two: "تجاهل التغييرين كليهما؟", other: `تجاهل كل التغييرات (${num(n)})؟` }),
    discardText: "ستُنسى، ولن يتغير شيء في اللعبة. لا يمكن التراجع عن هذا.",
    discardNo: "لا",
    changesList: "التغييرات بالترتيب",
    willNotApply: (n) =>
      plural(n, {
        zero: `${num(n)} تغييرات لن تُطبَّق كما هي. تراجع عنها أو تجاهل الكل.`,
        one: "تغيير واحد لن يُطبَّق كما هو. تراجع عنه أو تجاهل الكل.",
        two: "تغييران لن يُطبَّقا كما هما. تراجع عنهما أو تجاهل الكل.",
        few: `${num(n)} تغييرات لن تُطبَّق كما هي. تراجع عنها أو تجاهل الكل.`,
        many: `${num(n)} تغييرًا لن تُطبَّق كما هي. تراجع عنها أو تجاهل الكل.`,
        other: `${num(n)} تغيير لن تُطبَّق كما هي. تراجع عنها أو تجاهل الكل.`,
      }),
    opAdd: (to) => <>إضافة {to}</>,
    opAddFolder: (to) => <>إضافة المجلد {to}</>,
    opDelete: (path) => <>حذف {path}</>,
    opRename: (from, to) => <>إعادة تسمية {from} إلى {to}</>,
    opMkdir: (path) => <>مجلد جديد {path}</>,
    opFrom: (src) => <>من {src}</>,
    whyInvalid: (path) => <>{path} ليس مسارًا صالحًا في اللعبة.</>,
    whyMissing: (path) => <>{path} غير موجود في اللعبة.</>,
    whyExists: (path) => <>{path} موجود بالفعل.</>,
    whyFile: (path) => <>{path} ملف.</>,
    whyFolder: (path) => <>{path} مجلد.</>,
    whyInto: (path) => <>لا يمكن نقل {path} إلى داخل نفسه.</>,
    conflictTitle: (n) =>
      plural(n, {
        zero: `${num(n)} عناصر موجودة هنا بالفعل`,
        one: "عنصر واحد موجود هنا بالفعل",
        two: "عنصران موجودان هنا بالفعل",
        few: `${num(n)} عناصر موجودة هنا بالفعل`,
        many: `${num(n)} عنصرًا موجودًا هنا بالفعل`,
        other: `${num(n)} عنصر موجود هنا بالفعل`,
      }),
    conflictIn: (folder) => <>في {folder}:</>,
    conflictText:
      "يضع «استبدال» العناصر الجديدة مكانها: بعد تطبيق التغييرات يختفي المحتوى القديم نهائيًا، وقد يمنع ملف تالف اللعبة من الإقلاع. المجلد المضاف فوق مجلد يُدمج معه، وتُستبدل ملفاته ذات الأسماء نفسها.",
    replace: "استبدال",
    skip: "تخطي",
    cancel: "إلغاء",
    modeLabel: "طريقة التطبيق",
    checking: "جارٍ التحقق من طريقة تطبيق التغييرات",
    nothingToChange: "لا شيء لتغييره: تبقى اللعبة كما هي.",
    checkFailed: "تعذّر التحقق من التغييرات:",
    checkAgain: "التحقق مجددًا",
    inPlace: "في مكانها",
    rebuild: "إعادة بناء",
    rebuildNeeded: "تلزم إعادة البناء",
    cantApply: "لا يمكن التطبيق",
    changedDirectly: "تعديل مباشر",
    folderText: "تُكتب مباشرةً في المجلد.",
    inPlaceText: "تُكتب في الصورة.",
    inPlaceNeeds: (need, free) => `تُكتب في الصورة؛ تحتاج إلى ${iso(need)} من ${iso(free)} متاحة فيها.`,
    noRoom: (need, free) => `تحتاج التغييرات إلى ${iso(need)}، والمساحة المتاحة في الصورة ${iso(free)}.`,
    alwaysRebuilt: "يُعاد بناء صور ffpfsc و FPKG دائمًا.",
    rebuildText: "تُكتب صورة جديدة بجانبها وتحل محلها بعد التحقق منها.",
    rebuildNeeds: (need, free) =>
      `تُكتب صورة جديدة بجانبها (تلزم مساحة متاحة نحو ${iso(need)}، والمتاح ${iso(free)}) وتحل محلها بعد التحقق منها.`,
    keepText: "تُكتب صورة جديدة في المخرج أدناه، وتبقى الأصلية كما هي.",
    keepNeeds: (need, free) =>
      `تُكتب صورة جديدة في المخرج أدناه (تلزم مساحة متاحة نحو ${iso(need)}، والمتاح ${iso(free)})، وتبقى الأصلية كما هي.`,
    uploadLater: (n) =>
      plural(n, {
        zero: `تُفحص ${num(n)} ملفات من هذا المتصفح بعد رفعها، حين تضغط «تطبيق».`,
        one: "يُفحص ملف واحد من هذا المتصفح بعد رفعه، حين تضغط «تطبيق».",
        two: "يُفحص ملفان من هذا المتصفح بعد رفعهما، حين تضغط «تطبيق».",
        few: `تُفحص ${num(n)} ملفات من هذا المتصفح بعد رفعها، حين تضغط «تطبيق».`,
        many: `يُفحص ${num(n)} ملفًا من هذا المتصفح بعد رفعها، حين تضغط «تطبيق».`,
        other: `يُفحص ${num(n)} ملف من هذا المتصفح بعد رفعها، حين تضغط «تطبيق».`,
      }),
    decidedOnApply: (n) =>
      plural(n, {
        one: "تعتمد تغييرات أخرى على الملف القادم من هذا المتصفح، لذا تتحدد طريقة تطبيقها بعد رفعه، حين تضغط «تطبيق».",
        two: "تعتمد تغييرات أخرى على الملفين القادمين من هذا المتصفح، لذا تتحدد طريقة تطبيقها بعد رفعهما، حين تضغط «تطبيق».",
        other: `تعتمد تغييرات أخرى على ${count(n, FILES_GEN)} من هذا المتصفح، لذا تتحدد طريقة تطبيقها بعد رفعها، حين تضغط «تطبيق».`,
      }),
    sourceLocked: "يجري تطبيق تغييرات على هذه اللعبة. اختر مصدرًا آخر بعد انتهاء المهمة.",
    notOpened: (path) => <>لم يُفتح {path}: يجري تطبيق تغييرات على هذه اللعبة. افتحه مجددًا بعد انتهاء المهمة.</>,
    apply: "تطبيق",
    applyTip: "تطبيق كل التغييرات المدرجة هنا",
    applyChanges: (n: number) => (n === 0 ? "تطبيق التغييرات" : `تطبيق ${count(n, CHANGES_ACC)}`),
    noChanges: "لا توجد تغييرات بعد.",
    pickFirst: "اختر لعبة أولًا.",
    applyTitle: (n: number) =>
      `تطبيق ${count(n, { one: "تغيير واحد", two: "تغييرين", few: "تغييرات", many: "تغييرًا", other: "تغيير" })}؟`,
    applyInPlace: (name) => <>تُكتب مباشرةً في {name}. لا يمكن التراجع بعد إتمام ذلك.</>,
    applyRebuild: (name) => (
      <>تُكتب صورة جديدة بتغييراتك بجانب {name}، ويُتحقق منها، ثم توضع مكانها. لا يمكن التراجع بعد أن تحل محل الصورة.</>
    ),
    keepOriginal: "الإبقاء على الأصل",
    applyKeep: (out, name) => <>تُكتب صورة جديدة بتغييراتك في {out} ويُتحقق منها. يبقى {name} كما هو.</>,
    closeImage: "إن كانت اللعبة تعمل من هذه الصورة، فأغلقها أولًا.",
    closeFolder: "إن كانت اللعبة تعمل من هذا المجلد، فأغلقها أولًا.",
    applyRestores: "انقطع تحرير سابق لهذه الصورة: تُعاد الصورة أولًا إلى ما كانت عليه.",
    uploadingFile: (i: number, n: number) => `جارٍ رفع الملف ${num(i)} من ${num(n)}`,
    uploading: (i: number, n: number, sent: string, total: string) =>
      `جارٍ رفع الملف ${num(i)} من ${num(n)}: ${iso(sent)} من ${iso(total)}`,
    uploadLabel: "الرفع",
    uploadCancelled: "أُلغي الرفع. لم يتغير شيء في اللعبة.",
    applyRunning: "جارٍ تطبيق التغييرات. ينتظر التحرير حتى تنتهي المهمة (انظر «قائمة الانتظار»).",
    applyFailed: "لم تُطبَّق التغييرات:",
    applyRefused: "لا يمكن تطبيق التغييرات بهذه الطريقة:",
    interrupted: "انقطع تحرير سابق لهذه الصورة. تُعاد الصورة إلى ما كانت عليه قبل فحص تغييراتك التالية أو تطبيقها.",
  },
  // JobList.tsx
  jobs: {
    jobs: "المهام",
    pending: (n) =>
      plural(n, {
        zero: `${num(n)} قيد التشغيل أو في الانتظار`,
        one: "مهمة واحدة قيد التشغيل أو في الانتظار",
        two: "مهمتان قيد التشغيل أو في الانتظار",
        few: `${num(n)} مهام قيد التشغيل أو في الانتظار`,
        many: `${num(n)} مهمةً قيد التشغيل أو في الانتظار`,
        other: `${num(n)} مهمة قيد التشغيل أو في الانتظار`,
      }),
    allFinished: "اكتملت كلها",
    stages: {
      scan: "قراءة المصدر",
      preflight: "التحقق",
      check: "التحقق",
      plan: "التخطيط",
      compress: "الضغط",
      write: "الكتابة",
      measure: "حساب أحجام الحزم",
      pack: "الحزم",
      verify: "التحقق من الناتج",
      finalize: "الإنهاء",
      install: "التثبيت",
    },
    steps: {
      scan: "القراءة",
      preflight: "التحقق",
      check: "التحقق",
      plan: "التخطيط",
      compress: "الضغط",
      write: "الكتابة",
      measure: "القياس",
      pack: "الحزم",
      verify: "التدقيق",
      finalize: "الإنهاء",
      install: "التثبيت",
    },
    stepsLabel: "الخطوات",
    stepDone: (s) => `${s}: مكتملة`,
    stepFailed: (s) => `${s}: فشلت`,
    stepLater: (s) => `${s}: لم تبدأ بعد`,
    packingWriting: "الحزم والكتابة",
    rate: { read: "قراءة", compress: "ضغط", pack: "حزم", write: "كتابة" },
    showPath: "إظهار المسار",
    showFinder: "إظهار في Finder",
    showExplorer: "إظهار في Explorer",
    showFolder: "إظهار في المجلد",
    packTag: {
      lz4Pack: (level: string) => `LZ4: حزم · ${level}`,
      lz4Unpack: "LZ4: فك الحزم",
      zstdPack: (level: string) => `ZSTD: حزم · ${level}`,
      level: (n: number) => `المستوى ${num(n)}`,
      zstdUnpack: "ZSTD: فك الحزم",
      withRules: (tag) => `${tag} · قواعد مخصّصة`,
    },
    edit: "تحرير",
    editRebuild: "تحرير · إعادة بناء",
    transfer: "نقل",
    dlc: (n: number) => `DLC · ${num(n)}`,
    extract: "استخراج",
    job: (id) => `المهمة ${id}`,
    done: "اكتملت",
    cancelled: "أُلغيت",
    failed: "فشلت",
    cancelling: "جارٍ الإلغاء…",
    queued: "في الانتظار",
    held: "معلّقة",
    dismiss: "إخفاء",
    retry: "إعادة المحاولة",
    editRetry: "تعديل وإعادة المحاولة",
    checkedOk: (files) => `فُحص: ${files}، لا مشكلات`,
    checkedProblems: (files, n) =>
      `فُحص: ${files}، ${plural(n, { zero: "لا مشكلات", one: "مشكلة واحدة", two: "مشكلتان", few: `${num(n)} مشكلات`, many: `${num(n)} مشكلة`, other: `${num(n)} مشكلة` })}`,
    readOnly: (files) => `قُرئ: ${files}، لم يُكتب شيء`,
    retrying: "جارٍ البدء",
    stopJob: "إيقاف المهمة؟",
    cancel: "إلغاء",
    stopHint: "اضغط «إيقاف المهمة؟» مرة أخرى خلال 4 ثوانٍ لإيقافها.",
    remoteLabel: (name, device) => `${iso(name)}، مهمة على ${iso(device)}`,
    remoteTitle: (device) => `تعمل على ${iso(device)} وتستخدم ملفات هذا الجهاز: يمكنك هنا إلغاؤها فقط`,
    from: "من ",
    left: (d) => `المتبقي ${d}`,
    stepLeft: (d) => `المتبقي ${d} في هذه الخطوة`,
    inStep: (time) => `${time} في هذه الخطوة`,
    outputPath: "مسار الناتج",
    sourceDeleted: (v) => `حُذف المصدر: ${iso(v)}`,
    sourceKept: (v) => `أُبقي المصدر: ${iso(v)}`,
    sourcePartlyDeleted: (v) => `حُذف المصدر جزئيًا: ${iso(v)}`,
    checks: "الاختبارات",
    verifiedPlain: (n) =>
      plural(n, {
        zero: `تم التحقق: نجحت ${num(n)} اختبارات`,
        one: "تم التحقق: نجح اختبار واحد",
        two: "تم التحقق: نجح اختباران",
        few: `تم التحقق: نجحت ${num(n)} اختبارات`,
        many: `تم التحقق: نجح ${num(n)} اختبارًا`,
        other: `تم التحقق: نجح ${num(n)} اختبار`,
      }),
    verifiedFull: (n) => `نجح التحقق الكامل: ${count(n, CHECKS)}`,
    verifiedFast: (n) => `نجح التحقق السريع: ${count(n, CHECKS)}`,
    coverage: (checked, total, n) =>
      `فُحص ${checked} من ${total} في ${count(n, { one: "عيّنة واحدة", two: "عيّنتين", few: "عيّنات", many: "عيّنةً", other: "عيّنة" })}`,
    cantBuild: "تعذّر بناء هذه اللعبة:",
    cantEdit: "تعذّر تطبيق التغييرات:",
    cantExtract: "تعذّر الاستخراج:",
    cantTransfer: "تعذّر النقل:",
    cantBuildAs: (f) => (
      <>
        تعذّر بناء هذه اللعبة بصيغة <b>{f}</b>:
      </>
    ),
    log: (n) => `السجل (${num(n)})`,
    logLabel: "السجل",
  },
  // Storage text shared by Files.tsx, Packages.tsx, Edit.tsx and common.tsx (FreeSpace)
  library: {
    cantDelete: "تعذّر الحذف:",
    storageTip: "المساحة الحرة في التخزين الداخلي لجهاز PS5 (⁦/data⁩)",
    free: (free, total) => (
      <>
        متاح <b>{iso(free)}</b> من {iso(total)}
      </>
    ),
    deleting: (n) => `جارٍ حذف ${iso(n)}`,
  },
  // Storage.tsx, Files.tsx: the Storage tab (File explorer)
  storage: {
    title: "مستكشف الملفات",
    roots: "محركات الأقراص",
    location: "الموقع",
    folders: "المجلدات",
    up: "أعلى",
    upTip: "الصعود مجلدًا واحدًا",
    refresh: "تحديث",
    filter: "تصفية حسب الاسم",
    filterLabel: "تصفية هذا المجلد حسب الاسم",
    inFolder: (dirs, files) => `${count(dirs, FOLDERS)}، ${count(files, FILES)}`,
    matches: (n) => count(n, RESULTS),
    firstOf: (max, n) => `أول ${num(max)} من ${num(n)}`,
    truncated: "يحتوي هذا المجلد على أكثر من 10,000 عنصر: لا يُعرض منها إلا أول 10,000.",
    name: "الاسم",
    size: "الحجم",
    emptyFolder: "هذا المجلد فارغ.",
    noMatch: (f) => `لا شيء هنا يطابق «${iso(f)}».`,
    noRoots: "لا توجد محركات أقراص متاحة للتصفّح.",
    cantList: "تعذّر فتح هذا المجلد:",
    link: "رابط",
    linkTip: "رابط: يمكن فتحه، لكن لا يمكن إعادة تسميته أو نقله أو حذفه هنا",
    mounted: "مُركَّب",
    mountedTip: `مُركَّب بواسطة ${iso("ShadowMount+")}: أوقف اللعبة وأوقف تشغيل ${iso("ShadowMount+")} لحذفه أو إعادة تسميته أو نقله`,
    mountedNote: `الصور التي تحمل وسم «مُركَّب» يستخدمها ${iso("ShadowMount+")}: أوقف اللعبة وأوقف تشغيل ${iso("ShadowMount+")} لحذفها أو إعادة تسميتها أو نقلها.`,
    open: (n) => `فتح ${iso(n)}`,
    more: (n) => `إجراءات أخرى لـ ${iso(n)}`,
    rename: (n) => `إعادة تسمية ${iso(n)}`,
    renameTip: "إعادة التسمية (F2)",
    move: (n) => `نقل ${iso(n)}`,
    moveTip: "النقل إلى مجلد آخر",
    moveTitle: (n) => `نقل ${iso(n)} إلى`,
    remove: (n) => `حذف ${iso(n)}`,
    removeTip: "حذف (مفتاح Delete)",
    removeTipMac: "حذف (fn+Delete)",
    cantDelete: "تعذّر الحذف:",
    cantRename: "تعذّرت إعادة التسمية:",
    cantMove: "تعذّر النقل:",
    sameFolder: "إنه موجود في ذلك المجلد بالفعل.",
    deleted: (path) => `تم حذف ${iso(path)}`,
    renamed: (path) => `تمت إعادة التسمية إلى ${iso(path)}`,
    moved: (path) => `تم النقل إلى ${iso(path)}`,
    devices: "الأجهزة",
    thisDevice: "هذا الجهاز",
    otherDevice: "النقل إلى مجلد آخر يبقى على جهاز واحد: للنسخ بين الأجهزة استخدم شاشة «النقل».",
    loadingDevices: "جارٍ تحميل الأجهزة",
    noDeviceHint: "اقرن جهاز PS5 أو كمبيوتر، أو أضف NAS، لإدارة ملفاته هنا.",
    openConnect: "فتح «الاتصال»",
    dropMove: (folder) => `أفلِت للنقل إلى ${iso(folder)}`,
    cantCopy: "تعذّر النسخ:",
    copyNoFolder: "افتح مجلدًا على ذلك الجهاز أولًا.",
    copyOne: (name: string, to: string) => `جارٍ نسخ ${iso(name)} إلى ${iso(to)}. يظهر النقل في «قائمة الانتظار».`,
    copyMany: (n: number, to: string) =>
      `جارٍ نسخ ${count(n, { ...ITEMS, two: "عنصرين" })} إلى ${iso(to)}. يظهر النقل في «قائمة الانتظار».`,
  },
  // build/ (Build's pack settings and checks), JobList.tsx's pack tags
  pack: {
    help: "كيف يعمل الحزم",
    patch: "لا يمكن حزم حزمة تصحيح.",
    additionalContent: "لا يمكن حزم المحتوى الإضافي (بلا ⁦eboot.bin⁩).",
    levels: { fast: "سريع", medium: "متوسط", max: "أقصى" },
    levelNotes: {
      zstd: {
        fast: { text: "ZSTD 5. سريع، وحجم جيد. الافتراضي." },
        medium: { text: "ZSTD 9. أصغر، وأبطأ." },
        max: { text: "ZSTD 19. الأصغر؛ أبطأ بكثير، وذاكرة أكثر." },
      },
      lz4: {
        fast: { text: "LZ4 الافتراضي. الأسرع. الافتراضي." },
        medium: { text: "LZ4 HC 9. أصغر، وأبطأ." },
        max: { text: "LZ4 HC 12. الأصغر، والأبطأ." },
      },
    },
    freshIndex: (state: "stale" | "damaged" | "missing") =>
      `${state === "stale" ? "⁦ampr_emu.index⁩ قديم" : state === "damaged" ? "⁦ampr_emu.index⁩ تالف" : "لا يوجد ⁦ampr_emu.index⁩"}: سيكتب الحزم فهرسًا جديدًا.`,
    rules: {
      title: "قواعد مخصّصة (TOML)",
      titleWith: (name) => `قواعد مخصّصة (TOML): ${iso(name)}`,
      info: "ملف تعريف لاستراتيجية الحزم بصيغة ⁦ampr_pack.py⁩ من ⁦ampr_emu⁩ و⁦Lazy_AMPR⁩ يحدّد الملفات التي تُحزم والملفات التي تبقى منفصلة. تُطبَّق آخر قاعدة مطابقة؛ وتبقى ملفات النظام منفصلة دائمًا.",
      warn: "قد تؤدي القواعد الخاطئة إلى لعبة لا تعمل. احتفظ بنسخة.",
      pickTitle: "استراتيجية الحزم (ملف TOML)",
      clear: "مسح",
    },
  },
  // PackHelp.tsx
  packHelp: {
    title: "كيف يعمل الحزم",
    close: "إغلاق",
    body: () => (
      <>
        <h3>ZSTD</h3>
        <ol>
          <li>يحزم أصول اللعبة في أجزاء ZSTD، في مجلد أو صورة.</li>
          <li><b>سريع</b> (ZSTD 5) سريع؛ أما <b>متوسط</b> (9) و<b>أقصى</b> (19) فأصغر وأبطأ.</li>
          <li>في لعبة محزومة بـ ZSTD، يؤدي اختيار <b>بلا</b> إلى فك حزمها: فتعود الملفات العادية.</li>
        </ol>

        <h3>LZ4</h3>
        <ol>
          <li><b>قد لا تعمل بعض الألعاب.</b> احتفظ بنسخة.</li>
          <li>يحزم في أجزاء LZ4، في مجلد أو صورة: <b>سريع</b> (LZ4)، <b>متوسط</b> (HC 9)، <b>أقصى</b> (HC 12).</li>
          <li>يعمل على ⁦ampr-emu-ng⁩، كما تعمل حزم ZSTD.</li>
          <li>في لعبة محزومة بـ LZ4، يؤدي اختيار <b>بلا</b> إلى فك حزمها.</li>
        </ol>

        <h3>⁦ampr-emu-ng⁩</h3>
        <ol>
          <li>بيئة تشغيل AMPR الوحيدة التي يضمّنها Forge. يقرأ حزم ZSTD و LZ4؛ ويثبّته الحزم في ⁦fakelib/⁩.</li>
          <li>يستبدل البناء به ⁦ampr_emu⁩ الخاص باللعبة، ما لم تُبقِ «الإعدادات» على ⁦ampr_emu⁩. لا يحمل FPKG بيئة تشغيل: يوفّرها مُحمِّل الجهاز.</li>
          <li>أوقف تحديث fakelib في {iso("ShadowMount+")}، وإلا فسيستبدل بيئة التشغيل ولن تتمكن اللعبة من قراءة حزمها.</li>
        </ol>

        <h3>استراتيجية الحزم</h3>
        <ol>
          <li><b>حزم كل شيء ما عدا ملفات النظام</b> (⁦ZSTD⁩ و⁦LZ4⁩): كل الملفات ما عدا ⁦eboot.bin⁩ والملفات التنفيذية والوحدات و⁦sce_sys⁩ و⁦sce_module⁩ و⁦fakelib⁩ وملفات ⁦.ini⁩ (يبقى ⁦dlc_emu.ini⁩ قابلًا للتعديل)؛ ويقدّم ⁦ampr-emu-ng⁩ الباقي، بما فيه الصوت والفيديو.</li>
          <li>عند الحزم: من <b>قواعد مخصّصة (TOML)</b> اختر ملف تعريف بصيغة ⁦ampr_pack.py⁩ و⁦Lazy_AMPR⁩، على هذا الجهاز أو على جهاز آخر.</li>
          <li>تُطبَّق آخر قاعدة مطابقة؛ وتبقى ملفات النظام منفصلة دائمًا. قد تؤدي القواعد الخاطئة إلى لعبة لا تعمل.</li>
        </ol>
      </>
    ),
  },
  // Picker.tsx
  picker: {
    devices: "الأجهزة",
    thisDevice: "هذا الجهاز",
    gameFolder: "مجلد اللعبة",
    imageFile: "صورة أو أرشيف",
    builtIn: "المنتقي المدمج",
    builtInHint: `الأجهزة المقترنة و${iso("NAS")} والإشارات المرجعية`,
    drives: "محركات الأقراص",
    location: "الموقع",
    parent: "المجلد الأعلى",
    allDrives: "كل محركات الأقراص",
    truncated: (n) =>
      plural(n, {
        zero: `لا يُعرض إلا أول ${num(n)} عناصر.`,
        one: "لا يُعرض إلا العنصر الأول.",
        two: "لا يُعرض إلا العنصران الأولان.",
        few: `لا يُعرض إلا أول ${num(n)} عناصر.`,
        many: `لا يُعرض إلا أول ${num(n)} عنصرًا.`,
        other: `لا يُعرض إلا أول ${num(n)} عنصر.`,
      }),
    loading: "جارٍ التحميل",
    noDrives: "لم يُعثر على محركات أقراص.",
    noFolders: "لا توجد مجلدات هنا.",
    noImages: "لا توجد هنا مجلدات أو صور PS5 أو أرشيفات.",
    noFiles: (ext) => `لا توجد هنا مجلدات أو ملفات ${dotted(ext, " أو ")}.`,
    chooseFiles: (n) => (n === 0 ? "اختيار ملفات" : `اختيار ${count(n, FILES_GEN)}`),
    nothing: "لا توجد هنا مجلدات أو ملفات.",
    cantList: "تعذّر فتح هذا المجلد:",
    cancel: "إلغاء",
    chooseFolder: "اختيار هذا المجلد",
    netOnlyHere: "الأرشيفات و⁦FPKG⁩ تُفتح من هذا الجهاز فقط.",
  },
  // bookmarks.tsx: the bookmarked folders (Transfer and the File explorer)
  bookmarks: {
    label: "الإشارات المرجعية",
    add: "إضافة هذا المجلد إلى الإشارات المرجعية",
    remove: "إزالة الإشارة المرجعية",
    removeNamed: (name: string) => `إزالة الإشارة المرجعية ${iso(name)}`,
    full: "9 إشارات مرجعية كحد أقصى",
  },
  // DeviceTabs.tsx
  deviceTabs: {
    add: "إضافة جهاز",
    offline: "غير متصل",
    offlineNamed: (name: string) => `${iso(name)} · غير متصل`,
  },
  // common.tsx
  common: {
    folder: "مجلد",
    pickButton: "اختيار",
    pickAny: "مجلد اللعبة أو صورتها أو أرشيفها",
    source: "المصدر",
    accepted: "المصادر المقبولة",
    unknownTitle: "عنوان غير معروف",
    unsigned: (n: number) =>
      plural(n, {
        zero: `${num(n)} ملفات تنفيذية غير موقّعة، لذا لن تبدأ اللعبة. تحويل اللعبة يوقّعها.`,
        one: "ملف تنفيذي واحد غير موقّع، لذا لن تبدأ اللعبة. تحويل اللعبة يوقّعه.",
        two: "ملفان تنفيذيان غير موقّعين، لذا لن تبدأ اللعبة. تحويل اللعبة يوقّعهما.",
        few: `${num(n)} ملفات تنفيذية غير موقّعة، لذا لن تبدأ اللعبة. تحويل اللعبة يوقّعها.`,
        many: `${num(n)} ملفًا تنفيذيًا غير موقّع، لذا لن تبدأ اللعبة. تحويل اللعبة يوقّعها.`,
        other: `${num(n)} ملف تنفيذي غير موقّع، لذا لن تبدأ اللعبة. تحويل اللعبة يوقّعها.`,
      }),
    patch: "تصحيح",
    ps4: "PS4",
    additionalContent: "محتوى إضافي",
    reading: "جارٍ قراءة المصدر",
    unreadable: "مصدر غير قابل للقراءة",
    backport: "الباكبورت",
    emulators: "المحاكيات",
    declares: (fw) => `يُعلن ${fw}`,
    fwUnknown: "البرنامج الثابت غير معروف من ملفاته التنفيذية (لا يوجد SDK قابل للقراءة)",
    emulatorList: (names) => `المحاكيات: ${iso(names)}`,
    otherEmulator: "أخرى",
    sdk: (v) => `SDK ${v} (مُعلن)`,
    titleId: "معرّف اللعبة",
    version: "الإصدار",
    firmware: "البرنامج الثابت",
    fwDeclared: "معلن",
    fwBackport: "الباكبورت",
    fwExecutables: "الملفات التنفيذية",
    size: "الحجم",
    files: (n) => count(n, FILES),
    contentId: "معرّف المحتوى",
    entitlementKey: "مفتاح الاستحقاق",
    noAmpr: "ملف ⁦eboot.bin⁩ لا يستورد libSceAmpr",
    traceRuntime: "بيئة تتبّع LZ4 القديمة",
    noRuntime: "لا توجد بيئة تشغيل",
    packed: (kind) => `محزومة (⁦${kind}⁩)`,
    zstdKept: "حزم أصول ZSTD: يُبقي عليها التحويل",
    damaged: "حزم تالفة",
    unpacked: "غير محزومة",
    packedDetail: (files, volumes, percent) =>
      `${count(files, FILES)} في ${count(volumes, { one: "جزء واحد", two: "جزأين", few: "أجزاء", many: "جزءًا", other: "جزء" })}` +
      (percent === null ? "" : `، ${num(percent)}% من الحجم`),
    index: {
      stale: "⁦ampr_emu.index⁩ قديم: يحدّثه أي تحويل",
      damaged: "⁦ampr_emu.index⁩ تالف: يعيد أي تحويل كتابته",
      missing: "لا يوجد ⁦ampr_emu.index⁩: يكتبه أي تحويل",
    },
    runtimeAction: (a: "install" | "replace" | "keep" | "keepIfPacks") =>
      a === "install"
        ? "سيثبّت أي تحويل ⁦ampr-emu-ng⁩ المضمّن"
        : a === "replace"
          ? "سيستبدل أي تحويل بيئة التشغيل بـ ⁦ampr-emu-ng⁩ المضمّن"
          : a === "keep"
            ? "يُبقي عليه أي تحويل (الإعدادات)"
            : "يُبقي عليه أي تحويل إن كان يقرأ حزم LZ4، وإلا فيستبدله بـ ⁦ampr-emu-ng⁩",
    backportLibs: (exclusive, n) =>
      `${exclusive ? "fakelib2/، يُركّب وحده" : "fakelib/"}، ${count(n, { one: "مكتبة باكبورت واحدة", two: "مكتبتا باكبورت", few: "مكتبات باكبورت", many: "مكتبة باكبورت", other: "مكتبة باكبورت" })}`,
    findings: "ملاحظات التحقق المسبق",
    dlcTitle: (n) => `محتوى DLC مضمّن (${num(n)})`,
    dlcLabel: "محتوى DLC مضمّن",
    dlcAll: (note) => `كل محتوى DLC: ${note}.`,
    dlcIn: (folder, size) => `في ${iso(folder + "/")}، ${size}`,
    dlcNoData: "يفتحه محاكي DLC (⁦dlc_emu.ini⁩): ترخيص فقط، دون بيانات خاصة به",
    dlcStatus: (status) => `يفتحه محاكي DLC (⁦dlc_emu.ini⁩)، الحالة: ${status || "غير محددة"}`,
    dlcMerged: "مدمج في مجلدات اللعبة",
    backportFiles: "ملفات الباكبورت",
    emulatorsIn: "المحاكيات في fakelib",
    qr: (url) => `رمز QR: ${iso(url)}`,
    needsPassword: "يحتاج هذا الأرشيف إلى كلمة مرور.",
    enterPassword: "إدخال كلمة المرور",
    inArchive: (ext, size) => `داخل أرشيف ${iso(ext)} · ${iso(size)}`,
    archive: "الأرشيف",
    parts: (n) => count(n, { one: "جزء واحد", two: "جزءان", few: "أجزاء", many: "جزءًا", other: "جزء" }),
    archiveRoot: (root) => `اللعبة في ${iso(root)}`,
    archiveAtRoot: "اللعبة في جذر الأرشيف",
    solid: "متصل (solid)",
    encrypted: "محمي بكلمة مرور",
  },
  // delete.tsx
  delete: {
    title: (folder) => (folder ? "حذف هذا المجلد؟" : "حذف هذه الصورة؟"),
    text: (folder) =>
      folder
        ? "سيُحذف المجلد وكل ما فيه نهائيًا: لا سلة مهملات ولا تراجع. إذا توقف الحذف في منتصفه، فقد يكون جزء منه قد حُذف بالفعل."
        : "سيُحذف ملف الصورة نهائيًا: لا سلة مهملات ولا تراجع.",
    no: "لا",
    yes: "نعم، احذف",
    archiveTitle: "حذف هذا الأرشيف؟",
    archiveText:
      "سيُحذف ملف الأرشيف نهائيًا: لا سلة مهملات ولا تراجع. تبقى الأجزاء الأخرى من الأرشيف متعدد الأجزاء كما هي.",
    fileTitle: "حذف هذا الملف؟",
    fileText: "سيُحذف الملف نهائيًا: لا سلة مهملات ولا تراجع.",
  },
  // replace.tsx
  replace: {
    title: (n) =>
      plural(n, {
        zero: `${num(n)} عناصر موجودة هناك بالفعل`,
        one: "عنصر واحد موجود هناك بالفعل",
        two: "عنصران موجودان هناك بالفعل",
        few: `${num(n)} عناصر موجودة هناك بالفعل`,
        many: `${num(n)} عنصرًا موجودًا هناك بالفعل`,
        other: `${num(n)} عنصر موجود هناك بالفعل`,
      }),
    inFolder: (folder) => <>في {folder}:</>,
    more: (n) =>
      `بالإضافة إلى ${count(n, { one: "عنصر آخر", two: "عنصرين آخرين", few: "عناصر أخرى", many: "عنصرًا آخر", other: "عنصر آخر" })}`,
    text: "يضع «استبدال» العناصر الجديدة مكانها: تُفقد الملفات القديمة نهائيًا، بلا سلة مهملات ولا تراجع. والمجلد الموضوع على مجلد بالاسم نفسه يُدمج معه: تُستبدل الملفات ذات الأسماء نفسها، ويبقى كل ما عداها هناك.",
    cancel: "إلغاء",
    replace: "استبدال",
  },
  // password.tsx
  password: {
    title: "يحتاج هذا الأرشيف إلى كلمة مرور",
    text: "أدخل كلمة المرور لفتحه.",
    wrong: "كلمة المرور غير صحيحة. تحقّق منها وحاول مرة أخرى.",
    label: "كلمة المرور",
    cancel: "إلغاء",
    unlock: "فتح القفل",
    checking: "جارٍ التحقق",
  },
  // main-http.tsx
  launch: {
    failure: {
      loader:
        "تعذّر الوصول إلى مُحمِّل الحمولات على المنفذ 9021. شغّل أداة التحميل التلقائي (كسر الحماية) أولًا، ثم افتح Dump Forge مرة أخرى.",
      missing:
        "لم يُعثر على نسخة محفوظة من Dump Forge (في ⁦/data/dumpforge/⁩ أو على وحدة USB). حمّله مرة واحدة من كمبيوتر؛ وسيحفظ نسخة لتشغيله من هذه الأيقونة.",
      timeout:
        "بدأ تشغيل Dump Forge لكنه لم يستجب بعد 30 ثانية. ربما لا يزال قيد البدء (يكون الجهاز بطيئًا عند استيقاظه من وضع الراحة).",
      stopping: "لا يزال Dump Forge السابق قيد الإيقاف (يلغي مهامه وينظّف). انتظر قليلًا ثم أعد المحاولة.",
    },
    loadFailed: (e) => `تعذّر تحميل الصفحة: ${iso(e)}`,
    noAnswer: "لم يستجب Dump Forge",
    cantStart: "تعذّر تشغيل Dump Forge",
    retry: "إعادة المحاولة",
    starting: "جارٍ تشغيل Dump Forge…",
    client: {
      unreachable:
        "تعذّر الوصول إلى Dump Forge. تأكد من أن الحمولة لا تزال تعمل وأن هذا الجهاز على الشبكة نفسها.",
      noPlatform: "تعذّر تحديد ما إذا كان Dump Forge يعمل على PS5. حدّث الصفحة لإعادة المحاولة.",
      quitUnreachable: "تعذّر الوصول إلى Dump Forge لإيقافه.",
      stillAnswering: "لا يزال Dump Forge يستجيب بعد دقيقتين؛ تحقق من جهاز PS5.",
      gone: "لم يعد Dump Forge يُبلغ عنها (أُزيلت من سجل مهامه قبل ظهور نتيجتها)",
      uploadIncomplete: "لم يكتمل الرفع.",
    },
  },
  // target.tsx
  target: {
    ps4Kraken: {
      fast: { label: "سريع", note: { text: `المستوى 1 في ${iso("zlib")}: أسرع بناء. الافتراضي على ${iso("PS5")}.` } },
      balanced: { label: "متوازن", note: { text: `المستوى 6 في ${iso("zlib")}.` } },
      smallest: { label: "الأصغر", note: { text: `المستوى 9 في ${iso("zlib")}: أصغر حزمة. الافتراضي على الحاسوب.` } },
      stored: { label: "دون ضغط", note: { text: `دون ضغط، كما يكتبها ${iso("LibOrbisPkg")}. لحزمة تُثبَّت لكنها لا تبدأ.` } },
    },
    kraken: {
      fast: { label: "سريع", note: { text: `أسرع بناء. الافتراضي على ${iso("PS5")}.` } },
      balanced: { label: "متوازن", note: { text: "أصغر بنحو 2.6%، وأبطأ بنحو 6 أضعاف." } },
      smallest: { label: "الأصغر", note: { text: `أصغر بنحو 2.7%، وأبطأ بنحو 9 أضعاف. الأقرب إلى المستوى 7 في ${iso("Sony")}. الافتراضي على الحاسوب.` } },
      stored: { label: "دون ضغط", note: { text: "دون ضغط. لحزمة تُثبَّت لكنها لا تبدأ." } },
    },
    zlibHint: (n: number) =>
      n === 0 ? "المستوى 0: تُخزَّن كل الكتل كما هي." : n === 6 ? "المستوى 6: الافتراضي." : n < 6 ? `المستوى ${n}: أسرع، وأكبر قليلًا.` : `المستوى ${n}: أصغر، وأبطأ.`,
    imageInside: "الصورة الداخلية",
    imageInsideLabel: "الصورة داخل ffpfsc",
    compressionLevel: "مستوى الضغط",
    compression: "الضغط",
    fullVerify: "تحقق كامل",
    fullVerifyHint: "يعيد قراءة كل بايت للتحقق من الناتج. يستغرق وقتًا أطول.",
    deleteSource: "حذف المصدر",
    deleteSourceHint: "لا يمكن التراجع. لا يُحذف المصدر إلا بعد نجاح التحويل.",
    deleteSourceNas: "لا يمكن حذف لعبة على NAS من هنا.",
    deleteSourceStrip: "غير متاح أثناء استبعاد محاكي DLC: المصدر يحوي النسخة الوحيدة من بيانات DLC.",
    separator: "لا يمكن أن يحتوي الاسم على فاصل مجلدات؛ استخدم «تغيير» لاختيار المجلد.",
    badName: "لا يمكن أن يكون الاسم فارغًا أو أن يبدأ بنقطة أو ينتهي بنقطة أو مسافة أو أن يحتوي على محارف تحكم.",
    tooLong: (bytes, max, folder) =>
      folder
        ? `طويل جدًا: ${count(bytes, { one: "بايت واحد", two: "بايتان", few: "بايتات", many: "بايتًا", other: "بايت" })}، والحد الأقصى ${max} (UTF-8).`
        : `طويل جدًا: ${count(bytes, { one: "بايت واحد", two: "بايتان", few: "بايتات", many: "بايتًا", other: "بايت" })} قبل الامتداد، والحد الأقصى ${max} (UTF-8).`,
    pkgExt: (ext) => `ينتهي بـ ${iso(`.${ext}`)}، لكن FPKG يُحفظ بامتداد ${iso(".pkg")}: الامتداد هو ما يحدد برنامج التشغيل.`,
    otherExt: (ext, target) =>
      `ينتهي بـ ${iso(`.${ext}`)}، لكن الهدف ${target}: الامتداد هو ما يحدد برنامج التشغيل.`,
    extractInto: "الاستخراج إلى هذا المجلد",
    saveInto: "الحفظ في هذا المجلد",
    output: "الناتج",
    change: "تغيير",
    naming: "جارٍ اختيار الاسم…",
    chooseSourceFirst: "اختر مصدرًا أولًا",
    fileName: "اسم الملف",
    savedAs: (name, dir) => `سيُحفظ باسم ${iso(name)} في ${iso(dir)}`,
    inDir: (dir) => `في ${iso(dir)}`,
    generate: "إنشاء اسم من المحتوى",
  },
  // Formats.tsx (About's Output names) and target.tsx's name pattern: generated output names
  naming: {
    title: "أسماء المخرجات",
    parts: { title: "العنوان", title_id: "معرّف اللعبة", version: "الإصدار", pack: "نوع الحزم", region: "المنطقة", fw: "البرنامج الثابت" },
    template: "قالب الاسم",
    partsLabel: "إدراج جزء",
    insert: (part: string) => `إدراج ${part}`,
    inUse: (part) => `${part} موجود في القالب بالفعل`,
    example: "مثال",
    length: "الطول",
    bytes: (n, max) => `${n} من ${max} بايت.`,
    room: (n) => `يتبقى ${n} بايت للعنوان.`,
    noRoom: "لا تتبقى مساحة للعنوان: يُحذف العنوان.",
    versionOut: "يُحذف الإصدار لإفساح المجال.",
    cut: "يُقص الاسم عند 63 بايت.",
    idOnly: "نص القالب يملأ 63 بايت، لذا يُسمّى الإخراج بمعرّف اللعبة.",
    errors: {
      long: (max: number) => `لا يتجاوز القالب ${max} بايت.`,
      open: `توجد ${iso("{")} بلا ${iso("}")} تغلقها.`,
      close: `توجد ${iso("}")} بلا ${iso("{")} تفتحها.`,
      unknown: (token: string) => `${iso(`{${token}}`)} ليس جزءًا من الاسم: استخدم العنوان أو معرّف اللعبة أو الإصدار أو نوع الحزم أو المنطقة أو البرنامج الثابت.`,
      twice: (token) => `${iso(`{${token}}`)} مكرر في القالب: استخدم كل جزء مرة واحدة.`,
      char: (c: string) => `لا يمكن أن يحتوي الاسم على ${iso(c)}.`,
      control: "لا يمكن أن يحتوي الاسم على حرف تحكم.",
      needsName: "يحتاج الاسم إلى العنوان أو معرّف اللعبة.",
    },
    notSaved: "لم يُحفظ: تبقى الأسماء على آخر قالب صالح.",
    reset: "إعادة الضبط",
  },
  // UpdateToast.tsx
  update: {
    available: (v) => `يتوفر ${iso(`v${v}`)}`,
    update: "تحديث",
    later: "لاحقًا",
    updating: "جارٍ التحديث…",
    updatingNote: "يجري تنزيل الإصدار الجديد. سيُعاد تحميل هذه الصفحة بالإصدار الجديد تلقائيًا.",
    installingNote: "يجري تنزيل الإصدار الجديد وتثبيته. سيعاد تشغيل PS5 Dump Forge تلقائيًا.",
    installingStage: "جارٍ تثبيت التحديث… سيعاد تشغيل PS5 Dump Forge تلقائيًا.",
    downloading: "يُفتح التنزيل في متصفحك: ضع الملف الذي نزّلته مكان هذه النسخة (على Mac، اسحب التطبيق من صورة القرص إلى مجلد التطبيقات).",
    downloadingCli: "يُفتح التنزيل في المتصفح: استبدل أداة سطر الأوامر ⁦ps5-dump-forge⁩ بالملف الذي نزّلته، أو شغّل ⁦ps5-dump-forge update --install⁩ على الحاسوب الذي يعمل عليه.",
    failed: (v) => `تعذّر التحديث إلى ${iso(`v${v}`)}`,
    timeout: (v) => `لم يبدأ الإصدار ${iso(`v${v}`)} خلال دقيقة. إذا اكتمل تنزيله، فأوقف Dump Forge وافتحه من جديد لإكمال التحديث.`,
    retry: "إعادة المحاولة",
    close: "إغلاق",
  },
  // Connect.tsx, ConnectHelp.tsx: pairing, Autodiscovery, saved devices
  connect: {
    thisDevice: "هذا الجهاز",
    howItWorks: "كيفية الاتصال",
    ipAddress: "عنوان IP",
    seen: (n: number, unit: "now" | "m" | "h" | "d") =>
      unit === "m"
        ? `آخر ظهور: منذ ${count(n, MINUTES)}`
        : unit === "h"
          ? `آخر ظهور: منذ ${count(n, HOURS)}`
          : unit === "d"
            ? `آخر ظهور: منذ ${count(n, DAYS)}`
            : "آخر ظهور: الآن",
    listenError: (e) => `لا تستطيع الأجهزة الأخرى الوصول إلى هذا الجهاز: ${iso(e)}`,
    unavailable: (e) => `الاتصال غير متاح: ${iso(e)}`,
    loading: "جارٍ التحميل",
    discover: "الاكتشاف التلقائي",
    stop: "إيقاف",
    fileTransfer: "نقل الملفات",
    devices: "الأجهزة",
    show: "عرض",
    all: "الكل",
    onlineOf: (n, total) => `${num(n)} من ${num(total)} متصل`,
    sendFilesTo: (name) => `إرسال ملفات إلى ${iso(name)}`,
    userIs: (user) => `المستخدم ${iso(user)}`,
    nearby: "بالقرب منك",
    nearbyNone: "لم يُعثر على أجهزة جديدة",
    addDevice: "إضافة جهاز",
    addressExample: "192.168.1.20 أو nas.local",
    addByProtocol: "أو أضف حسب البروتوكول:",
    savedEmpty: "لا توجد أجهزة محفوظة بعد",
    savedEmptyHint:
      "يعثر «الاكتشاف التلقائي» على Forge والتخزين الشبكي في هذه الشبكة. أقرِن جهازًا واسمح بالإقران عليه، أو احفظ NAS.",
    online: "متصل",
    offline: "غير متصل",
    computer: "كمبيوتر",
    address: "العنوان",
    keyId: "معرّف المفتاح",
    lastSeen: "آخر ظهور",
    status: "الحالة",
    never: "أبدًا",
    unknown: "غير معروف",
    forget: "نسيان",
    forgetNote: "يزيل «نسيان» الإقران من هذا الجهاز فقط. لاستخدامه مرة أخرى، أقرِنه من جديد.",
    close: "إغلاق",
    cancel: "إلغاء",
    pairTitle: "إقران جهاز",
    pair: "إقران",
    connectTo: "اتصال",
    probing: (address) => `جارٍ التحقق من ${iso(address)}`,
    pairing: "جارٍ الإقران",
    waitingFor: (address) => `في انتظار أن يسمح ${iso(address)} بالإقران`,
    checkNumber: "رقم التحقق",
    checkHint: "يجب أن يطابق الرقم الذي يعرضه الجهاز الآخر.",
    denied: "رفض الجهاز الآخر الإقران.",
    timedOut: "لم يسمح أحد بالإقران على الجهاز الآخر في الوقت المحدد.",
    pairBusy: "لدى الجهاز الآخر طلبات إقران أخرى في الانتظار. أعد المحاولة بعد دقيقة.",
    alreadyPaired: "ذلك الجهاز حفظ هذا الجهاز من قبل. انسَه هناك أولًا، ثم أقرِنه من جديد.",
    tooManyAttempts: "طلبات مرفوضة كثيرة جدًا. أعد المحاولة بعد 10 دقائق.",
    pairPromptTitle: (name) => `هل تريد الإقران مع ${iso(name)}؟`,
    pairPromptBody: (name, platform, ip) =>
      `يريد ${iso(name)} (${iso(platform)}، ${iso(ip)}) الإقران مع هذا الجهاز. يستطيع الجهاز المقترن قراءة ملفات هذا الجهاز وإضافة ملفات جديدة.`,
    pairPromptCheck: (name) => `لا تسمح بذلك إلا إذا عرض ${iso(name)} رقم التحقق نفسه.`,
    allow: "سماح",
    deny: "رفض",
    notPaired: "لم يعد الجهاز الآخر يعرف هذا الجهاز. أقرِنه من جديد.",
    searching: "جارٍ البحث في هذه الشبكة",
    forge: "Forge",
    save: "حفظ",
    kindNas: "NAS",
    nasAddTitle: (protocol) => `إضافة NAS عبر ${protocol}`,
    nasEditTitle: (protocol) => `تعديل NAS عبر ${protocol}`,
    nasName: "الاسم",
    nasAddressHint: "عنوان IP أو اسم المضيف؛ أضف :المنفذ إن لم يكن 445",
    nasUser: "اسم المستخدم",
    nasUserHint: "اتركه فارغًا للدخول كضيف",
    ftpAddressHint: "عنوان IP أو اسم المضيف؛ أضف :المنفذ إن لم يكن 21",
    nfsAddressHint: "عنوان IP أو اسم المضيف؛ أضف :المنفذ إن لم يكن 2049",
    ftpUserHint: "اتركه فارغًا للدخول دون اسم",
    ftpNote: "لا يُشفَّر FTP، ولا بيانات الدخول كذلك.",
    nfsNote: "لا يحتاج NFS إلى تسجيل دخول: يتصل Forge بصلاحيات الجذر (NFSv4.1، وإلا NFSv3)، لذا يجب أن يسمح التصدير على الخادم لهذا الجهاز. لا يُشفَّر NFS.",
    nasPassword: "كلمة المرور",
    nasPasswordKeep: "اتركها فارغة للإبقاء على كلمة المرور المحفوظة",
    guest: "ضيف",
    passwordSaved: "محفوظة",
    passwordNone: "لا توجد",
    edit: "تعديل",
    nasForgetNote: "يزيل «نسيان» هذا الـ NAS وكلمة مروره المحفوظة من هذا الجهاز.",
    thisBrowser: "هذا المتصفح",
    uploadPick: "اختيار ملفات للرفع",
    uploading: (name, i, n) => `جارٍ رفع ${iso(name)} (${num(i)} من ${num(n)})`,
    uploaded: "اكتمل الرفع",
    uploadSkipped: (names) => `لم يُرفع، إذ يوجد هناك مجلد أو رابط بالاسم نفسه: ${iso(names)}.`,
    uploadedBefore: (done, n) => `الملفات المرفوعة: ${num(done)} من ${num(n)}. تبقى على هذا الجهاز.`,
    cantUpload: "تعذّر الرفع:",
    send: "إرسال",
    downloadHere: "التنزيل من هذا الجهاز",
    wholeRoot: "لا يمكن إرسال جهاز أو مشاركة أو محرك أقراص بالكامل: اختر مجلدًا داخله.",
    helpPhone: "امسح رمز QR لفتح هذه الصفحة على هاتف. هناك، يرفع «النقل» ملفات الهاتف إلى هذا الجهاز وينزّل ملفات هذا الجهاز إلى الهاتف.",
    help: [
      "يربط «الاتصال» نسخ Dump Forge على جهاز PS5 وأجهزة الكمبيوتر لديك في الشبكة نفسها.",
      "للإقران، شغّل «الاكتشاف التلقائي» واختر «إقران» في «بالقرب منك»، أو اكتب عنوانًا في «إضافة جهاز»، ثم اسمح بذلك على الجهاز الآخر. لا تسمح إلا إذا عرضت الشاشتان رقم التحقق نفسه.",
      "يُضاف NAS (SMB وFTP وNFS) بالطريقة نفسها. الأجهزة المقترنة وأجهزة NAS مصادر للألعاب ووجهات للإخراج معًا، ولا تُعدَّل ألعابها هناك.",
      "ينسخ «النقل»، في القائمة الجانبية، الملفات والمجلدات بين أي منها. ولا يُستبدل أي اسم موجود بالفعل في الوجهة إلا بعد تأكيدك.",
    ],
    helpSecurity: "لا شيء مما يُرسَل بين الأجهزة مشفّر: يمكن لأي شخص على شبكتك قراءته. وتُحفَظ كلمة مرور NAS على هذا الجهاز دون تشفير. استخدم «الاتصال» على شبكتك المنزلية فقط.",
    helpSpeed: "يرسل «اختبار السرعة»، في صف جهاز مقترن أو في تفاصيله، ⁦128 MiB⁩ إليه ويستلم ⁦128 MiB⁩ منه، دون كتابة شيء على القرص، ويعرض سرعة الشبكة في كل اتجاه.",
    speedTest: "اختبار السرعة",
    speedTestWith: (name) => `اختبار السرعة مع ${iso(name)}`,
    speedTesting: "جارٍ الاختبار",
    speedResult: (up, down) => `الرفع ${iso(`${up} MB/s`)} · التنزيل ${iso(`${down} MB/s`)}`,
    speedFailed: "فشل اختبار السرعة:",
    speedNote: "يرسل ⁦128 MiB⁩ ويستلم ⁦128 MiB⁩ منه؛ لا يُكتب شيء على القرص.",
    installTitle: "Dump Forge على PS5",
    ps5Address: "عنوان PS5",
    install: "التثبيت على PS5",
    installHint: "يتطلب مُحمِّل ELF على الجهاز يستمع على الشبكة (المنفذ 9021).",
    findingRelease: "جارٍ البحث عن الإصدار على GitHub",
    installing: (v, host) => `جارٍ تثبيت Dump Forge ${v} على ${iso(host)}`,
    installed: (v, host) => `يبدأ Dump Forge ${v} على ${iso(host)}. اقرنه من «إضافة جهاز» بعد تشغيله.`,
    noRelease: "تعذّر العثور على إصدار Dump Forge لـ PS5 على GitHub. تحقّق من اتصال هذا الكمبيوتر بالإنترنت، ثم أعد المحاولة.",
    otherPayload: "أي حمولة ELF أخرى:",
    sendPayload: "إرسال حمولة",
    pickPayload: "اختر حمولة ELF",
    sendingPayload: (name, host) => `جارٍ إرسال ${iso(name)} إلى ${iso(host)}`,
    sentPayload: (name, size, host) => `أُرسلت ${iso(name)} ‏(${size}) إلى ${iso(host)}.`,
    helpInstallTitle: "ثبّت Dump Forge على PS5 بنقرة واحدة",
    helpInstallText: "استخدم بطاقة تثبيت Dump Forge لإرسال الحمولة إلى الجهاز. يُنزّل الإصدار المطابق من GitHub (أو الأحدث) ويشغّله.",
  },
  // Install.tsx, InstallDialog.tsx, Files.tsx and Connect.tsx's Install pkg
  install: {
    cantInstall: "تعذّر التثبيت:",
    content: { game: "لعبة", patch: "تصحيح", additional_content: "محتوى إضافي", unknown: "غير معروف" },
    install: "تثبيت",
    installName: (name) => `تثبيت ${iso(name)}`,
    tag: "تثبيت",
    title: "تثبيت هذه الحزمة؟",
    titleOn: (device) => `تثبيت هذه الحزمة على ${iso(device)}؟`,
    file: "الملف",
    game: "اللعبة",
    titleId: "معرّف اللعبة",
    version: "الإصدار",
    size: "الحجم",
    text: "يجلب PS5 الحزمة من Dump Forge ويثبّتها. أبقِ Dump Forge قيد التشغيل حتى تنتهي المهمة.",
    reinstall: "إذا كانت هذه اللعبة مثبّتة بالفعل، يحذف PS5 النسخة المثبّتة قبل أن يثبّت هذه.",
    cancel: "إلغاء",
    confirm: "تثبيت",
    installPkg: "تثبيت pkg",
    installPkgOn: (device) => `تثبيت حزمة على ${iso(device)}`,
    pickTitle: "اختر الحزم لتثبيتها",
    // Install.tsx
    showList: (n: number) => `عرض ${INST_PKGS(n)}`,
    titleMany: (n: number, device?: string) =>
      device ? `تثبيت ${INST_PKGS(n)} على ${iso(device)}؟` : `تثبيت ${INST_PKGS(n)}؟`,
    total: "الحجم الإجمالي",
    screen: "التثبيت",
    add: "إضافة حزم",
    clear: "مسح",
    queued: "الحزم المراد تثبيتها",
    emptyHint: "اضغط «تثبيت» على حزمة في «التخزين» أو «النقل»، أو أضف حزمًا هنا.",
    remove: (name: string) => `إزالة ${iso(name)} من القائمة`,
    installN: (n: number) => `تثبيت ${INST_PKGS(n)}`,
    installOn: "التثبيت على",
    noPs5: "لا يوجد PS5 مقترن متصل. افتح «الاتصال» للاقتران أو الإيقاظ.",
    openConnect: "فتح «الاتصال»",
    needPackages: "أضف حزمة أولًا.",
    offline: (device: string) => `${device} غير متصل. أيقظه أو اختر جهاز PS5 آخر.`,
    startedMany: (n: number, device?: string) =>
      device ? `يثبّت ${iso(device)} ${INST_PKGS(n)}. تظهر المهام في «قائمة الانتظار».` : `جارٍ تثبيت ${INST_PKGS(n)}. تظهر المهام في «قائمة الانتظار».`,
    failedSome: (n: number) => `لم تبدأ ${INST_PKGS(n)}:`,
  },
  // Build's and Edit's Restore metadata online switch (build/options.tsx, Edit.tsx)
  metadata: {
    tag: "البيانات الوصفية",
    cant: "تعذّرت استعادة البيانات الوصفية:",
    label: "استعادة البيانات الوصفية عبر الإنترنت",
    buildHint: `قبل البناء، يُنزّل ${iso("param.json")} والصور والصوت وجداول ${iso("PlayGo")} لهذا الإصدار من خادم تحديثات ${iso("Sony")} ويضعها في الناتج حيث تختلف. لا تتغيّر اللعبة نفسها. يحتاج إلى الإنترنت؛ ومن دونه يستمر البناء كما هو.`,
    buildSummary: `يضع البيانات الوصفية من ${iso("Sony")} في الناتج (لا تتغيّر اللعبة)`,
  },
  // workbench/: the hub, the tools' header, empty and closing cards
  workbench: {
    title: "منضدة العمل",
    pickText: "مجلد لعبة أو صورة. كل أداة هنا تُفتح عليها.",
    pickGame: "اختيار لعبة",
    pickFirst: "اختر لعبة أولًا. تُفتح هذه الأدوات عليها.",
    noGame: "لا توجد لعبة",
    noGamePicked: "لم تُختر لعبة",
    change: "تغيير",
    open: "فتح",
    more: "أدوات أخرى",
    isNew: "جديد",
    needsPkg: `يتطلب ${iso(".pkg")}`,
    summary: "الملخّص",
    groups: { check: "الفحص", change: "التعديل", package: "الحزم" },
    tools: {
      edit: {
        name: "تحرير الملفات",
        line: "إضافة الملفات واستبدالها وإعادة تسميتها وحذفها واستخراجها. يتغيّر المجلد مباشرةً، وتتغيّر الصورة في مكانها إن سمحت صيغتها، أو تُبنى نسخة جديدة.",
        empty: "اختر لعبة لإضافة ملفاتها أو استبدالها أو إعادة تسميتها أو حذفها.",
      },
      check: {
        name: "فحص اللعبة",
        line: "يجد ما قد يمنع اللعبة من البدء.",
        empty: "اختر لعبة لفحص ما قد يمنعها من البدء.",
      },
      compare: {
        name: "المقارنة",
        line: "ما يختلف عن نسخة ثانية. يطلب تلك اللعبة.",
        empty: "اختر اللعبة A أولًا. ثم تطلب المقارنة النسخة الثانية B.",
      },
      languages: {
        name: "اللغات",
        line: "يزيل اللغات التي لا تلعب بها.",
        empty: "اختر لعبة لإزالة اللغات التي لا تلعب بها.",
      },
      metadata: {
        name: "استعادة البيانات الوصفية",
        line: `ملفات ${iso("sce_sys")} الأصلية من خادم Sony. تحتاج إلى الإنترنت.`,
        empty: `اختر لعبة لاستعادة ملفات ${iso("sce_sys")} الخاصة بها من خادم Sony.`,
      },
      dlc: {
        name: "حزم DLC",
        line: `حزمة FPKG منفصلة لكل DLC في ${iso("dlc_emu.ini")}. تبقى اللعبة كما هي.`,
        empty: "اختر لعبة لبناء حزم DLC الخاصة بها.",
      },
      patch: {
        name: "تطبيق التصحيح",
        line: "حزمة تصحيح ولعبتها الأساسية، تُبنيان في اللعبة المحدَّثة.",
        empty: `اختر حزمة تصحيح (${iso(".pkg")}) لتطبيقها على لعبتها الأساسية.`,
      },
      makepatch: {
        name: "إنشاء تصحيح",
        line: "حزمة تحديث من لعبة أساسية ومجلد للملفات المتغيرة.",
        empty: `اختر الحزمة الأساسية للعبة (${iso(".pkg")}) لإنشاء تحديث لها.`,
      },
    },
    /** The Queue's tags of a Dump check and a Compare job. */
    patchTag: "تصحيح",
    makePatchTag: "إنشاء تصحيح",
    makePatchType: `حزمة تحديث للعبتها الأساسية: ثبّتها فوق الأساس عبر ${iso("Debug Settings › Package Installer")}.`,
    checkTag: "فحص اللعبة",
    compareTag: "المقارنة",
  },
  // workbench/Patch.tsx: the Apply patch tool
  wbPatch: {
    heading: "اللعبة الأساسية",
    lead: `الحزمة الأساسية التي صُنع منها هذا التصحيح: اللعبة نفسها، بالإصدار الذي سبق التحديث. يحتوي التصحيح على ما تغيّر فقط؛ ويُقرأ الباقي من الحزمة الأساسية.`,
    pick: `اختيار ${iso(".pkg")} الأساسي`,
    pickTitle: `${iso(".pkg")} الخاص باللعبة الأساسية`,
    ps4Lead: "تحديث PS4 مدموج في لعبته: اللعبة بإصدار التحديث، بأي صيغة.",
    ps4PickTitle: `${iso(".pkg")} الخاص بلعبة PS4`,
    notPs4Game: "ليست هذه الحزمة لعبة PS4: اختر اللعبة التي صُنع لها هذا التحديث.",
    changeBase: "تغيير",
    pickFirst: "اختر الحزمة الأساسية أولًا",
    isPatch: `هذه الحزمة هي نفسها تصحيح؛ والأساس هو ${iso(".pkg")} الخاص باللعبة نفسها.`,
    otherGame: (base: string, patch: string) => `هذه الحزمة هي ${iso(base)} وليست ${iso(patch)}: يُطبَّق التصحيح على لعبته فقط.`,
    noContentId: `ليس لهذه الحزمة ${iso("Content ID")}.`,
    onDevice: "يجب أن تكون الحزمة الأساسية على هذا الجهاز.",
    baseLine: (title: string, id: string, version: string) => `${iso(title)} · ${iso(id)} · ${iso(version)}`,
    target: "الصيغة",
    output: "الناتج",
    outputPending: "جارٍ تسمية الناتج…",
    pickOutput: "مجلد الحزمة الجديدة",
    sumBuilds: (title: string, version: string) => `يبني ${iso(title)} ${iso(version)} من التصحيح وحزمته الأساسية.`,
    space: (free: string | null, dir: string) =>
      free === null ? null : (
        <>
          متاح {iso(free)} في <span className="path">{iso(dir)}</span>. حجم التصحيح نفسه غير معروف قبل المهمة.
        </>
      ),
    go: "تطبيق التصحيح",
    running: "جارٍ تطبيق التصحيح",
    failed: (why: string) => `فشل التصحيح: ${iso(why)}`,
  },
  // workbench/MakePatch.tsx: the Make patch tool
  wbMakePatch: {
    notPkg: `إنشاء التصحيح يحتاج إلى الحزمة الأساسية للعبة: اختر ${iso(".pkg")}.`,
    isPatch: `هذه الحزمة هي نفسها تصحيح؛ والأساس هو ${iso(".pkg")} الخاص باللعبة نفسها.`,
    isDlc: "هذه الحزمة محتوى إضافي، وليست لعبة.",
    isPs4: "حزمة PS4 لا تصلح أساسًا: إنشاء التصحيح مخصص لألعاب PS5.",
    onDevice: "يجب أن تكون الحزمة الأساسية على هذا الجهاز.",
    heading: "التغييرات",
    lead: "مجلد مرتّب مثل اللعبة، ويحتوي فقط على الملفات المراد تغييرها أو إضافتها.",
    pick: "اختيار مجلد التغييرات",
    pickTitle: "مجلد الملفات المتغيرة",
    change: "تغيير",
    pickFirst: "اختر مجلد التغييرات أولًا",
    output: "الناتج",
    outputPending: "جارٍ تسمية الناتج…",
    pickOutput: "مجلد الحزمة الجديدة",
    sumBase: (title: string, version: string) => `الأساس: ${iso(title)} ${iso(version)}.`,
    sumVersion: (version: string) => `الإصدار: أعلى بخطوة واحدة من ${iso(version)}، ما لم يحدد ${iso("param.json")} الخاص بالمجلد إصدارًا.`,
    space: (free: string | null, dir: string) =>
      free === null ? null : (
        <>
          متاح {iso(free)} في <span className="path">{iso(dir)}</span>. حجم التصحيح نفسه غير معروف قبل المهمة.
        </>
      ),
    go: "إنشاء التصحيح",
    running: "جارٍ إنشاء التصحيح",
    failed: (why: string) => `فشل إنشاء التصحيح: ${iso(why)}`,
  },
  // workbench/Dlc.tsx: the DLC packages tool
  wbDlc: {
    heading: `في ${iso("dlc_emu.ini")} الخاص بهذه اللعبة`,
    count: (n: number, of: number, size: string) => `اختيرت ${num(n)} من ${num(of)}، والمحتوى ${size}`,
    lead: `يبني حزمة FPKG منفصلة لكل DLC؛ وتبقى اللعبة كما هي. لا يُحذف ${iso("dlc_emu.ini")} الخاص بها ولا مجلدات DLC.`,
    none: `لا يوجد DLC في ${iso("dlc_emu.ini")} الخاص بهذه اللعبة. لا يُعثر على DLC داخل الحزم المضغوطة.`,
    content: (size: string) => `مجلد المحتوى، ${size}`,
    licence: "الترخيص فقط",
    licenceNoData: "الترخيص فقط، بلا بيانات",
    notBuildable: "ليس في [PSAC] ولا [PSAL]: لا حزمة",
    output: "مجلد الناتج",
    sameFolder: "مجلد اللعبة نفسه",
    pickTitle: "مجلد حزم DLC",
    note: `حزمة FPKG واحدة لكل DLC، باسم Content ID الخاص به؛ وتُتخطّى الحزمة الموجودة أصلًا في هذا المجلد. يُقرأ «مجلد المحتوى» أو «الترخيص فقط» من مجلد كل DLC بجوار ملف ini، لا من قسمه. لا يُعثر على DLC داخل الحزم المضغوطة.`,
    sumList: (n: number, names: string) => `${count(n, PKGS)}: ${iso(names)}`,
    sumNone: "لم يُختر أي DLC",
    sumInto: (dir: string) => (
      <>
        حزمة FPKG واحدة لكل DLC، باسم Content ID الخاص به، في <span className="path">{iso(dir)}</span>
      </>
    ),
    sumStays: "تبقى اللعبة كما هي",
    space: (size: string, free: string | null, dir: string) =>
      free === null ? (
        `المحتوى المطلوب حزمه ${size}.`
      ) : (
        <>
          المحتوى المطلوب حزمه {size}. المساحة الحرة {free} في <span className="path">{iso(dir)}</span>.
        </>
      ),
    go: (n: number) => `بناء ${count(n, { ...PKGS, two: "حزمتين" })}`,
    goNone: "بناء الحزم",
    pickFirst: "اختر لعبة أولًا.",
    chooseFirst: "اختر DLC أولًا.",
  },
  // workbench/Check.tsx
  wbCheck: {
    last: "آخر فحص",
    none: "لم يُفحص بعد. يقرأ «تشغيل الفحص» كل ملف ويسرد ما قد يمنع اللعبة من البدء.",
    when: (time: string, files: string, size: string) => `${time}، قُرئ كل ملف بالكامل، ${files}، ${size}`,
    changedSince: "قديم: تغيّرت اللعبة منذ ذلك الحين",
    outOfDate: (n: number) => `قديم: بانتظار ${count(n, EDITS)}`,
    problems: "المشكلات",
    warnings: "التحذيرات",
    passed: "اجتاز الفحص",
    /** A finding's title by core's kind; core's own text says the rest. */
    what: {
      missing: "ملف تحتاجه اللعبة مفقود",
      unreadable: "ملف لا يمكن قراءته بالكامل",
      module_case: "اسم وحدة يختلف في حالة الأحرف",
      case_collision: "أسماء تختلف في حالة الأحرف فقط",
      unsigned: "ملف تنفيذي غير موقّع",
      ampr_index: `${iso("ampr_emu.index")} لا يطابق اللعبة`,
      leftover: "ملف غير مكتمل متبقٍّ",
      packs: "حزم تالفة",
    },
    pass: {
      missing: { what: `${iso("param.json")} و${iso("eboot.bin")} موجودان`, why: "تحتاج اللعبة إلى كليهما لتُقرأ وتبدأ." },
      unreadable: { what: "كل ملف يُقرأ بالكامل", why: "لم ينتهِ ملف قبل بلوغ حجمه ولم تفشل قراءة أي ملف." },
      module_case: { what: "أسماء الوحدات تطابق ما تحمّله اللعبة", why: "تفرّق PS5 بين الأحرف الكبيرة والصغيرة." },
      case_collision: { what: "لا أسماء تختلف في حالة الأحرف فقط", why: `لا يمكن لاسمين كهذين أن يشتركا في مجلد على ${iso("exfat")}.` },
      unsigned: { what: "لا ملفات تنفيذية غير موقّعة", why: "يبدأ كل ملف تنفيذي كما هو." },
      ampr_index: { what: `لا ${iso("ampr_emu.index")} قديم`, why: "لا فهرس حزم يخالف ملفات اللعبة." },
      leftover: { what: "لا مهمة متوقفة", why: "لا ملف غير مكتمل ولا سجل تراجع ينتظر بجوار اللعبة." },
      packs: { what: "لا حزم تالفة", why: "تُقرأ فهارس الحزم ورؤوس مجلداتها مرة أخرى بشكل سليم." },
    },
    addRename: "إضافة إعادة التسمية إلى التحرير",
    renamePending: "إعادة التسمية بانتظار التطبيق في التحرير",
    cantQueue: "لا يستطيع «تحرير الملفات» قبول إعادة التسمية الآن: ما زال يقرأ اللعبة أو يطبّق التغييرات. حاول مرة أخرى عندما ينتهي.",
    compareCopy: "المقارنة بنسخة",
    fixedByConversion: "يُصلحه أي تحويل",
    truncated: "تُسرد أول 1,000 نتيجة فقط من كل نوع.",
    reads: "يقرأ كل ملف في اللعبة بالكامل",
    readsN: (files: string, size: string) => `يقرأ كل ملف في اللعبة بالكامل: ${files}، ${size}`,
    pendingLine: (n: number) => `يقرأ اللعبة كما هي على القرص: يُحتسب ${count(n, EDITS)} بانتظار التطبيق بعد «تطبيق»`,
    nothing: "الفحص لا يغيّر شيئًا في اللعبة.",
    pickFirst: "اختر لعبة أولًا.",
    run: "تشغيل الفحص",
    running: "جارٍ الفحص",
    failed: (error: string) => `فشل الفحص: ${iso(error)}`,
  },
  // workbench/Compare.tsx
  wbCompare: {
    games: "الألعاب المقارَنة",
    a: "A",
    b: "B",
    path: (label: string, path: string) => `${label}: ${iso(path)}`,
    noB: "B: لم تُختر بعد",
    pickBButton: "اختيار B",
    how: "طريقة المقارنة",
    fast: "سريعة",
    full: "كاملة",
    fastTitle: "الأسماء والأحجام",
    fullTitle: `${iso("BLAKE3")} لكل ملف بالحجم نفسه`,
    fastLine: "سريعة: تقارن الأسماء والأحجام ولا تقرأ أي ملف",
    fullLine: `كاملة: تقرأ أيضًا كل ملف بالحجم نفسه في اللعبتين وتقارن ${iso("BLAKE3")} الخاص به`,
    result: (other: string, full: boolean) => `قورنت بـ ${iso(other)}، ${full ? "حسب المحتوى" : "حسب الحجم"}.`,
    added: "أُضيفت في B",
    removed: "أُزيلت في B",
    changed: "تغيّرت",
    same: "متطابقة",
    status: { added: "مضاف", removed: "مُزال", changed: "متغيّر" },
    differences: "الفروق",
    changedOnly: "المتغيّرة فقط",
    identical: "لا فروق: لدى B الملفات نفسها الموجودة في A.",
    filter: "تصفية حسب المسار",
    filterLabel: "تصفية الفروق حسب المسار",
    shown: (shown: string, of: string) => `يُعرض ${shown} من ${of}. الحجم هو حجم الملف في B، والفرق هو B ناقص A.`,
    truncated: (n: string) => `تُسرد أول ${n} من الفروق فقط؛ والأعداد دقيقة.`,
    nothing: "المقارنة لا تغيّر شيئًا في أي من اللعبتين.",
    pickFirst: "اختر اللعبة A أولًا ثم B.",
    pickB: "اختر B، النسخة التي ستُقارَن بها.",
    samePath: "B هو المسار نفسه كـ A.",
    compare: "مقارنة",
    running: "جارٍ المقارنة",
    failed: (error: string) => `فشلت المقارنة: ${iso(error)}`,
  },
  // workbench/Languages.tsx
  wbLanguages: {
    keep: "اللغات المراد الإبقاء عليها",
    declared: (n: number) => `${count(n, LANGS)} لها ملفاتها الخاصة`,
    loading: "جارٍ البحث عن ملفات اللغات…",
    failed: (error: string) => `تعذّرت قراءة لغات اللعبة: ${iso(error)}`,
    none: "لا لغة غير الافتراضية لها ملفات خاصة هنا، لذا لا شيء يُزال.",
    defaultWhy: "اللغة الافتراضية للعبة، تبقى دائمًا.",
    loose: (size: string) => `${size} منفصلة`,
    keepTag: "إبقاء",
    removeTag: "إزالة",
    deleteTag: "حذف",
    packedTag: "تبقى: داخل الحزم",
    candidates: (n: number) => `${count(n, FILES)} مرشحة`,
    more: (n: string) => `و${n} أخرى`,
    truncated: "في اللعبة ملفات كثيرة جدًا: فُحصت أول 200,000 ملف فقط.",
    cantQueue: "لا يستطيع «تحرير الملفات» قبول عمليات الحذف الآن. افتح «تحرير الملفات» وانتظر حتى ينتهي من قراءة اللعبة ثم أرسلها مرة أخرى.",
    removes: (n: number, names: string) => `يزيل ${count(n, { ...LANGS, two: "لغتين" })}: ${names}`,
    removesNone: "لا يزيل أي لغة: تبقى كلها",
    size: (files: string, size: string) => `${files}، ${size}. تبقى الملفات داخل الحزم أو المشتركة بين اللغات`,
    experimental: "تجريبي: تحديد الملفات التي تخص لغة ما تخمين مبني على أسمائها. راجع القائمة في «تحرير الملفات» قبل التطبيق",
    nothing: "لا يُحذف شيء هنا: تذهب عمليات الحذف إلى «تحرير الملفات» كتغييرات بانتظار التطبيق، أو إلى «البناء» كملفات تُستبعد.",
    useInBuild: "استخدام في البناء",
    sendToEdit: "إرسال إلى تحرير الملفات",
    pickFirst: "اختر لعبة أولًا.",
    untick: "ألغِ تحديد اللغات التي تريد إزالتها.",
    noLoose: "ملفات هذه اللغات داخل الحزم فقط: لا شيء يمكن إزالته.",
  },
  // workbench/Metadata.tsx
  wbMetadata: {
    title: "ملفات اللعبة وملفات Sony",
    none: "تُنزَّل ملفات Sony لهذا الإصدار أولًا وتُقارَن بملفات اللعبة. لا يُكتب شيء حتى تستعيد.",
    restored: "تمت الاستعادة. قارن مرة أخرى لترى الملفات كما هي الآن.",
    file: "الملف",
    inGame: "في اللعبة",
    onSony: "على خادم Sony",
    state: "الحالة",
    same: "متطابق",
    differs: "مختلف",
    keepRuntime: "الإبقاء على إصدار بيئة التشغيل في اللعبة",
    bytesNote: "«متطابق» و«مختلف» يقارنان بايتات الملفات لا أحجامها.",
    link: "رابط البيانات الوصفية أو ملفها",
    linkPlaceholder: "فارغ: رابط اللعبة نفسها من ⁦param.json⁩",
    pickTitle: "اختر ⁦XML⁩ الإصدار أو manifest أو ⁦_sc.pkg⁩",
    compares: `ينزّل ملفات ${iso("sce_sys")} من Sony لهذا الإصدار ويقارنها بملفات اللعبة؛ ولا يكتب شيئًا`,
    restores: (n: number, names: string) => `يستعيد ${count(n, FILES_GEN)}: ${iso(names)}`,
    noFile: "لم يُختر أي ملف",
    allSame: "ملفات اللعبة تطابق ملفات Sony: لا شيء يُستعاد.",
    downloads: (size: string) => `ينزّلها مرة أخرى (${size}) ثم يكتبها كتعديل واحد يظهر في قائمة الانتظار`,
    keepsRuntime: "يُبقي إصدار بيئة التشغيل في اللعبة",
    originalRuntime: "يستعيد إصدار بيئة التشغيل الأصلي أيضًا",
    needsInternet: "يحتاج إلى الإنترنت.",
    compare: "المقارنة بملفات Sony",
    again: "المقارنة مرة أخرى",
    restore: (n: number) => `استعادة ${count(n, FILES_GEN)}`,
    pickFirst: "اختر لعبة أولًا.",
    running: "جارٍ العمل",
    failed: (error: string) => `فشل: ${iso(error)}`,
    confirmTitle: (n: number) => `استعادة ${count(n, FILES_GEN)}؟`,
    confirmFolder: "تُكتب الملفات مباشرةً في مجلد اللعبة. لا يمكن التراجع.",
    confirmImage: "تتغيّر الصورة. لا يمكن التراجع؛ وإذا فشلت الاستعادة أُعيدت الصورة كما كانت.",
  },
  // App.tsx: the side rail
  rail: {
    build: "البناء",
    settings: "الإعدادات",
    queue: "قائمة الانتظار",
    transfer: "النقل",
    install: "تثبيت",
    collapse: "طيّ القائمة",
    expand: "توسيع القائمة",
  },
  // Queue.tsx
  queue: {
    empty: "لا توجد مهام بعد. تظهر هنا مهام البناء والتحرير والنقل والتثبيت.",
    counts: (running: number, queued: number, failed: number, done: number): string =>
      [
        running && `قيد التشغيل: ${num(running)}`,
        queued && `في الانتظار: ${num(queued)}`,
        failed && `فشلت: ${num(failed)}`,
        done && `اكتملت: ${num(done)}`,
      ]
        .filter(Boolean)
        .join("، ") || "لا شيء لعرضه",
    retryFailed: (n: number): string => (n > 0 ? `إعادة محاولة الفاشلة (${num(n)})` : "إعادة محاولة الفاشلة"),
    retrying: (i: number, n: number) => `تجري إعادة المحاولة: ${num(i)} من ${num(n)}`,
    clearFinished: "مسح المنتهية",
    hold: "تعليق الطابور",
    start: "بدء الطابور",
    heldNote: "الطابور معلّق: تنتظر المهام الجديدة حتى تبدأ الطابور.",
    filters: { all: "الكل", running: "نشطة", failed: "فشلت", done: "اكتملت" },
    filterLabel: "عرض",
    noneShown: "لا توجد مهام تطابق هذا المرشّح.",
  },
  // Settings.tsx
  settings: {
    appearance: "المظهر",
    theme: "السمة",
    themeHint: "الداكنة تناسب التلفاز، والفاتحة تناسب غرفة مضيئة.",
    dark: "داكنة",
    light: "فاتحة",
    scheme: "نظام الألوان",
    schemeHint: "لون التمييز في التطبيق كله.",
    schemes: { abyss: "الهاوية", ember: "الجمر", moss: "الطحلب", cobalt: "الكوبالت", dusk: "الغسق", rose: "الورد", sand: "الرمل", volt: "فولت", mono: "أحادي اللون" },
    advanced: "خيارات متقدمة",
    advancedOpen: "إظهار الخيارات المتقدمة دائمًا",
    advancedHint:
      "يعرض كل الحزم والصيغ دون «المزيد»، ويُبقي كل الأقسام المطوية مفتوحة. أوقفه ليبقى «البناء» قصيرًا.",
    showPacks: "إظهار اختيار الحزم",
    showPacksHint: "يتيح حزم اللعبة بـ ZSTD أو LZ4 في «البناء». مفعّل دائمًا مع «إظهار الخيارات المتقدمة دائمًا».",
    systemPicker: "استخدام منتقي ملفات النظام",
    systemPickerHint: `يفتح نافذة الملفات الخاصة بهذا الكمبيوتر عند الاختيار. لا تعرض الأجهزة المقترنة ولا ${iso("NAS")} وأجهزة الشبكة الأخرى المحفوظة في «الاتصال» ولا الإشارات المرجعية؛ ولهذه يُعرض أيضًا المنتقي المدمج عند الاختيار.`,
    bundled: (version: string) => `${version} (مضمّنة)`,
    replaceAmprEmu: "استبدال ampr_emu بـ ampr-emu-ng",
    installedGames: "إظهار الألعاب المثبّتة",
    installedGamesHint:
      "يعرض الألعاب المثبّتة (⁦/user/app⁩) بجانب ⁦/data⁩ في نوافذ الاختيار ومستكشف الملفات، ليصبح ملف ⁦app.pkg⁩ للعبة FPKG مثبّتة مصدرًا للبناء أو التعديل. للقراءة فقط: لا يُغيَّر ولا يُحذف شيء هناك. لا يمكن قراءة لعبة تجارية.",
    languageHint: "لغات النظام إلى أن تختار لغة.",
    outputGroup: "الناتج",
    outputDir: "مجلد الإخراج الافتراضي",
    outputDirHint: "تُحفظ الحزم هنا. فارغ: مجلد اللعبة المفتوحة.",
    outputDirNone: "مثل مجلد اللعبة",
    outputDirChoose: "اختر مجلدًا",
    outputDirClear: "مسح",
    notificationsGroup: "PS5",
  },
  // JobList.tsx: a finished job's result
  result: {
    file: "الناتج",
    type: "النوع",
    size: "الحجم",
    files: "الملفات",
    time: "الوقت",
    verified: "تم التحقق",
    verifiedFast: "تم التحقق (سريع)",
    verifiedFull: "تم التحقق (كامل)",
    notVerified: "لم يُبلَّغ عن أي فحص",
    checks: "الفحوص:",
    copy: "نسخ التفاصيل",
    copied: "تم النسخ",
    copyFailed: "لا يمكن النسخ هنا",
    ofSource: (pct: number) => `${num(pct, 1)}% من ملفات اللعبة`,
    filesN: (n: number) => count(n, FILES),
    to: "كُتب في",
    took: (d: string) => `استغرق ${d}`,
    kinds: {
      pkg: "FPKG: قابلة للتثبيت على PS5 يدعم FPKG",
      exfat: "صورة exfat: يركّبها ShadowMount+، قابلة للكتابة",
      ffpkg: "صورة ffpkg ‏(UFS2): يركّبها ShadowMount+، قابلة للكتابة",
      ffpfs: "صورة ffpfs ‏(PFS): يركّبها ShadowMount+",
      ffpfsc: "صورة ffpfsc ‏(PFS مضغوط): يركّبها ShadowMount+ للقراءة فقط",
      folder: "مجلد اللعبة",
    } as Record<string, string | undefined>,
    zstdFolder: "مجلد بحزم ZSTD",
    lz4Folder: "مجلد بحزم LZ4",
    withPacks: (image: string, kind: string) => `${image}، والملفات في حزم ${kind}`,
    edited: (what: string) => `${what}، عُدّل في مكانه`,
    rebuilt: (what: string) => `${what}، أُعيد بناؤه`,
    rebuiltNew: (what: string) => `${what}، ملف جديد`,
    extracted: "الملفات المستخرجة",
    transferred: "الملفات المنسوخة",
    installed: "سُلّمت الحزمة إلى مثبّت PS5",
  },
  // JobList.tsx: the log panel
  log: {
    lines: (n: number, of?: number): string =>
      of === undefined ? count(n, LINES) : `${num(n)} من ${count(of, LINES)}`,
    filter: "تصفية",
    copy: "نسخ",
    copied: "تم النسخ",
    copyFailed: "فشل النسخ",
    save: "حفظ",
    clear: "مسح",
    cleared: "تم المسح",
  },
  // common.tsx: the source card's fact chips
  sourceChips: {
    sdk: (v: string) => `SDK ${v}`,
    firmware: (v: string) => `FW ${v}+`,
  },
  // prefs.tsx: Advanced's badge
  advanced: {
    changed: "مُعدّلة",
    defaults: "الافتراضية",
  },
  // build/*: the Build screen
  build: {
    summary: "الملخص",
    addToQueue: "إضافة إلى قائمة الانتظار",
    queued: "أُضيف إلى قائمة الانتظار",
    openQueue: "فتح قائمة الانتظار",
    started: (name) => `جارٍ بناء ${iso(name)}`,
    dlcLeftOut: (n) =>
      plural(n, {
        zero: `لا يوجد DLC خارج هذه الحزمة.`,
        one: `عنصر DLC واحد ليس في هذه الحزمة. ابنِه على حدة.`,
        two: `عنصرا DLC ليسا في هذه الحزمة. ابنِهما على حدة.`,
        few: `${num(n)} عناصر DLC ليست في هذه الحزمة. ابنِها على حدة.`,
        many: `${num(n)} عنصر DLC ليست في هذه الحزمة. ابنِها على حدة.`,
        other: `${num(n)} عنصر DLC ليست في هذه الحزمة. ابنِها على حدة.`,
      }),
    space: (free: string, dir: string, needed: string) => (
      <>
        المساحة الحرة في <span className="path">{iso(dir)}</span>: {free}، والمطلوب نحو {needed}
      </>
    ),
    needed: (needed: string) => `المطلوب نحو ${needed}`,
    spaceRaw: "تُفحص المساحة كأن لا شيء مضغوط.",
    estimate: "تقدير",
    advanced: "خيارات متقدمة",
    options: "الخيارات",
    fastVerify: "تحقق سريع: تُفحص كل البُنى، وتُعاد قراءة عيّنة من البيانات.",
    fullVerify: "تحقق كامل: تُعاد قراءة كل بايت.",
    deleted: "يُحذف المصدر بعد نجاح البناء. لا يمكن التراجع.",
    zstdBackport:
      "أصول هذه اللعبة محزومة بـ ZSTD وفهرس ZSTD يتضمّن الباكبورت: ابنِها مرة واحدة دون حزم، ثم أزل الباكبورت.",
    lz4Backport:
      "أصول هذه اللعبة محزومة بـ LZ4 وبيان LZ4 يتضمّن الباكبورت: ابنِها مرة واحدة دون حزم، ثم أزل الباكبورت.",
    backportLeftOut: (n: number) => `يُستبعد من ⁦fakelib/⁩ ${count(n, BACKPORT_LIBS)}.`,
    // Build.tsx: what moved to Workbench, and its Dump check
    dlcMoved: "تتوفر أدوات إضافية في منضدة العمل.",
    dlcOpen: "فتح حزم DLC",
    /** After the Dump check link: one problem it found. */
    checkProblem: (path: string | null, detail: string) => (
      <>
        : {path !== null && !detail.includes(path) && <span className="path">{iso(path)} </span>}
        {iso(detail)}
      </>
    ),
    checkStale: (time: string) => `فحص اللعبة: فُحصت ${time}، قبل آخر تغيير في اللعبة`,
    checkMore: (n: number) => `و${count(n, ISSUES)} أخرى`,
    checkedAt: (time: string, n: number) => `فحص اللعبة: فُحصت ${time}، قبل ${count(n, EDITS)} بانتظار التطبيق`,
    // fromWorkbench.tsx
    fromWorkbench: "من منضدة العمل",
    experimental: "تجريبي",
    wbRemove: "إزالة",
    wbLeaveOut: (n: number, names: string) => `استبعاد ${count(n, { ...LANGS, two: "لغتين" })}: ${names}`,
    wbFiles: (n: number, size: string) => `${count(n, FILES)} منفصلة، ${size}. يحتفظ المصدر بها: يستبعدها البناء وحده.`,
    wbSummary: (n: number, size: string, names: string) => `يستبعد ${count(n, { ...LANGS, two: "لغتين" })} (${size}): ${names}`,
    wbDeletes: (n: number) => `«حذف المصدر» يحذف نهائيًا أيضًا ${count(n, FILES_GEN)} مستبعدة: لا يحتويها أي ناتج.`,
    wbLeftOut: (size: string) => `${size} من اللغات المستبعدة`,
    // ps4Whole.tsx
    ps4WholeTitle: "لعبة مستخرجة مع تحديثها",
    ps4WholeSwitch: "هذه هي اللعبة كاملة، مع تحديثها المثبّت",
    ps4WholeHint: "لا تفعّل هذا إلا إذا كان المصدر يحتوي على اللعبة كاملة: التحديث وحده أصغر بكثير من اللعبة.",
    ps4WholeBlocked: `تعذّر البناء: المصدر مُعلَّم على أنه تحديث ${iso("PS4")}. إذا كان هو اللعبة كاملة مع تحديثها المثبّت ففعّل المفتاح أعلاه؛ وإلا فافتحه في «تعديل» لاستخراج ملفاته.`,
    // ps4Update.tsx
    ps4UpdateTitle: "تطبيق التحديث",
    ps4UpdateNone: "بلا تحديث: البناء هو اللعبة كما هي.",
    ps4UpdatePickTitle: "ملف .pkg لتحديث PS4",
    ps4UpdateLine: (title: string, version: string) => `${title} · ${version}`,
    ps4UpdateNotUpdate: "هذه الحزمة ليست تحديث PS4.",
    ps4UpdateSummary: (version: string) => `يدمج التحديث ${version} في اللعبة: الناتج هو اللعبة بالإصدار ${version}.`,
    packsTitle: "الهدف",
    packs: "الحزم",
    more: "المزيد",
    moreTip: "صيغ أخرى",
    cards: {
      folder: "ملفات عادية، تُنسخ إلى أي مكان، ويشغّلها ShadowMount+",
      pkg: "تُثبَّت على PS5 مثل حزمة لعبة",
      exfat: "يركّبها ShadowMount+ وتُفتح على الحاسوب",
      ffpkg: "صورة UFS2 لـ ShadowMount+، ويمكن تركيبها للكتابة",
      ffpfs: "صورة PFS بلا ضغط، بأسماء ملفات ASCII فقط",
      ffpfsc: "أصغر صورة: مضغوطة، وتُركَّب دائمًا للقراءة فقط",
      lz4: "أصول محزومة بـ LZ4، في مجلد عادي",
    },
    zstdFolderCard: "أصول محزومة بـ ZSTD، في مجلد عادي",
    packCards: {
      nonePlain: "ملفات اللعبة كما هي",
      unpack: "يعيد كتابة الحزم ملفاتٍ عادية",
      keepZstd: "تُبقى حزم ZSTD بايتًا ببايت",
      keepLz4: "تُبقى حزم LZ4 بايتًا ببايت",
      zstd: "لعبة أصغر وتحميل أسرع، مع ampr-emu-ng",
      repackZstd: "يفك حزم LZ4 ويحزمها من جديد بـ ZSTD",
      lz4: "يحزم الأصول بـ LZ4، مع ampr-emu-ng",
      repackLz4: "يفك حزم ZSTD ويحزمها من جديد بـ LZ4",
    },
    naming: "الناتج: يجري إنشاء الاسم",
    output: (name: string, dir: string) => (
      <>
        الناتج: <b className="path">{iso(name)}</b> في <span className="path">{iso(dir)}</span>
      </>
    ),
    choices: { none: "بلا", zstd: "ZSTD", lz4: "LZ4" },
    levelLabel: (level: string, engine: string, n: number) => `${level}، ${engine} ${n}`,
    sumKeepZstd: "تُبقى حزم ZSTD بايتًا ببايت.",
    sumKeepLz4: "تُبقى حزم LZ4 بايتًا ببايت.",
    sumKeepPlain: "تُحوَّل ملفات اللعبة كما هي.",
    sumUnpack: (engine: string) => `تُعاد كتابة حزم ${engine} ملفاتٍ عادية.`,
    sumPack: (engine: string, level: string) => `تُحزم ملفات اللعبة في أجزاء ${engine} (${level}).`,
    sumRepack: (from: string, to: string, level: string) => `تُفك حزم ${from} وتُحزم من جديد بـ ${to} (${level}).`,
    sumRules: (name: string) => `تختار القواعد المخصصة ${iso(name)} الملفات التي تُحزم.`,
    ps4Pkg: "PS4 FPKG",
    ps4Note: "لعبة PS4: بلا حزم أو backport أو بيئة تشغيل AMPR؛ يُنتج FPKG حزمة PS4 مزيّفة.",
    sumInside: (format: string, level: number) => `في الداخل: ${format}، مستوى zlib ${level}.`,
    ngInstalled: "يُثبَّت ampr-emu-ng في ⁦fakelib/libSceAmpr.sprx⁩.",
    ngReplaced: (old: string) => `يُستبدل ${iso(old)} الخاص باللعبة بـ ampr-emu-ng.`,
    ngReplacedTrace: "تُستبدل بيئة تشغيل التتبّع القديمة الخاصة باللعبة بـ ampr-emu-ng.",
    ngKept: (old: string) => `يُبقى ${iso(old)} الخاص باللعبة.`,
    ngUpdated: (v: string) => `يُستبدل ${iso(`ampr-emu-ng${v}`)} الخاص باللعبة بالنسخة المضمّنة.`,
    ngSame: (v: string) => `يُبقى ${iso(`ampr-emu-ng${v}`)} الخاص باللعبة.`,
    pkgNoRuntime: "تُستبعد بيئة تشغيل AMPR من FPKG: يوفّرها مُحمِّل الجهاز.",
    recommended: "موصى به",
    stripDlcEmu: "استبعاد مُحاكي DLC",
    stripDlcEmuHint: `يستبعد ${iso("dlc_emu.ini")} ووحدات مُحاكي DLC في ${iso("fakelib")} ومجلدات DLC. ابنِ حزم DLC من «حزم DLC» في ${iso("Workbench")}.`,
    resultTitle: "تقريبًا، بعد البناء",
    resultNow: "اللعبة الآن",
    resultCustomRules: "قواعد مخصصة: بلا تقدير",
    backportTitle: "الباكبورت",
    backportNone: "لا يوجد باكبورت في هذه اللعبة.",
    backportPlain: "للتحويل العادي فقط: دون إنشاء حزم أو فكّها.",
  },
  // TransferPane.tsx: one device's pane of the Transfer screen
  transfer: {
    pane: (device) => `الملفات على ${iso(device)}`,
    roots: "محركات الأقراص",
    location: "الموقع",
    up: "أعلى",
    upTip: "الصعود مجلدًا واحدًا",
    refresh: "تحديث",
    filter: "تصفية حسب الاسم",
    filterLabel: "تصفية هذا المجلد حسب الاسم",
    inFolder: (dirs, files) => `${count(dirs, FOLDERS)}، ${count(files, FILES)}`,
    matches: (n) => count(n, RESULTS),
    firstOf: (max, n) => `أول ${num(max)} من ${num(n)}`,
    truncated: "يحتوي هذا المجلد على أكثر من 10,000 عنصر: لا يُعرض منها إلا أول 10,000.",
    name: "الاسم",
    size: "الحجم",
    select: (name) => `تحديد ${iso(name)}`,
    open: (name) => `فتح ${iso(name)}`,
    selected: (n) => `المحدد: ${count(n, ITEMS)}`,
    clear: "مسح",
    clearTip: "مسح التحديد",
    dragItems: (n) => count(n, ITEMS),
    dropHere: (path) => `أفلِت للإرسال إلى ${iso(path)}`,
    notHere: "افتح مجلدًا لإرسال الملفات إليه.",
    emptyFolder: "هذا المجلد فارغ.",
    noMatch: (f) => `لا شيء هنا يطابق «${iso(f)}».`,
    noRoots: "لا توجد محركات أقراص متاحة للتصفّح.",
    cantList: "تعذّر فتح هذا المجلد:",
    loading: "جارٍ التحميل",
    link: "رابط",
    linkTip: "رابط: يمكن فتحه، لكن لا يمكن تحديده",
    mounted: "مُركَّب",
    mountedTip: `مُركَّب بواسطة ${iso("ShadowMount+")}: أوقف اللعبة وأوقف تشغيل ${iso("ShadowMount+")} لتحديده`,
    withTitle: "النقل مع",
    loadingDevices: "جارٍ تحميل الأجهزة",
    noneHint: "أقرِن Dump Forge آخر أو أضف NAS من «الاتصال»، أو شغّل جهازًا محفوظًا.",
    openConnect: "فتح «الاتصال»",
    deviceOffline: (device) => `${iso(device)} غير متصل. ستظهر ملفاته مجددًا عند عودته.`,
    copyTo: (n, device) => `نسخ ${count(n, ITEMS)} إلى ${iso(device)}`,
    copyNoFolder: (device) => `افتح على ${iso(device)} المجلد الذي تريد النسخ إليه.`,
    installOn: (device) => `التثبيت على ${iso(device)}`,
    dropFiles: "أفلِت الملفات هنا لرفعها",
    uploadInto: (folder) => `تذهب إلى ${iso(folder)}، المجلد المعروض على هذا الجهاز.`,
    uploadNoFolder: "افتح مجلدًا على هذا الجهاز للرفع إليه.",
    foldersLeftOut: (names) => `لا تُرفع المجلدات، بل الملفات فقط: ${iso(names)}.`,
    downloadFiles: (n) => `تنزيل ${count(n, FILES)}`,
    downloadNone: "حدّد ملفات على هذا الجهاز لتنزيلها (لا تُنزَّل المجلدات).",
  },
  duration: { s: (s) => `${s} ث`, ms: (m, s) => `${m} د ${s} ث`, hm: (h, m) => `${h} س ${m} د` },
};

export default ar;
