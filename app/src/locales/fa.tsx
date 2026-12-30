// Persian (Farsi). Typed as `Messages` (en.tsx's shape): tsc fails on a missing key.
// UI terms: بازی (game), ساخت (build), تبدیل (conversion), بسته‌بندی (pack),
// پچ (patch), محیط اجرایی (runtime), فراداده (metadata).

import type { ReactNode } from "react";

import { num, plural as localePlural } from "../i18n";
import type { Messages } from "./en";

/** Isolate a runtime value (path, name, URL or backend text) from the RTL text around it. */
const iso = (v: string) => `\u2066${v}\u2069`;
/** Keep a localized phrase or a whole duration together in the RTL text around it. */
const rtlIso = (v: string) => `\u2067${v}\u2069`;
/** A value which may be either translated text or a raw English fallback. */
const localizedText = (v: string) => (/[\u0600-\u06ff]/.test(v) ? rtlIso(v) : iso(v));
const node = (v: ReactNode): ReactNode => (typeof v === "string" ? iso(v) : v);

/**
 * CLDR puts zero in Persian's `one` category. Use an explicit zero form when one is
 * supplied, otherwise the plural form, so zero never turns into «یک».
 */
const plural = (n: number, forms: Parameters<typeof localePlural>[1]): string =>
  n === 0 ? forms.zero ?? forms.other : localePlural(n, forms);

/** Persian uses the same noun form after a number; keep the count and its noun together. */
const count = (n: number, noun: string): string =>
  plural(n, { zero: `${num(n)} ${noun}`, one: `یک ${noun}`, other: `${num(n)} ${noun}` });

const dottedFa = (ext: string[]) => ext.map((e) => iso(`.${e}`)).join(" یا ");

const fa: Messages = {
  // App.tsx
  app: {
    screens: "بخش‌ها",
    active: (n) => `، ${count(n, "کار فعال")}`,
    failedUnseen: (n) => `، ${count(n, "کار ناموفق")}`,
    doneUnseen: (n) => `، ${count(n, "کار انجام‌شده")}`,
    jobDone: (name) => `${iso(name)} انجام شد`,
    jobFailed: (name) => `${iso(name)} ناموفق بود`,
    edit: "ویرایش",
    workbench: "میز کار",
    storage: "ذخیره‌سازی",
    connect: "اتصال",
    disconnected: "قطع اتصال",
    connected: (n) => count(n, "دستگاه"),
    offline: "آفلاین، در حال تلاش مجدد…",
    stop: "توقف",
    stillRunning: (n) =>
      plural(n, {
        zero: `${num(n)} کار هنوز در حال اجرا است`,
        one: "یک کار هنوز در حال اجراست",
        other: `${num(n)} کار هنوز در حال اجرا هستند`,
      }),
    job: (id) => `کار ${num(id)}`,
    quitNote: (web, n) =>
      plural(n, {
        one: web
          ? `توقف ${iso("Dump Forge")}، کار را متوقف می‌کند و خروجی ناقص آن را حذف می‌کند.`
          : "خروج، کار را متوقف می‌کند و خروجی ناقص آن را حذف می‌کند.",
        other: web
          ? `توقف ${iso("Dump Forge")}، کارها را متوقف می‌کند و خروجی‌های ناقص آن‌ها را حذف می‌کند.`
          : "خروج، کارها را متوقف می‌کند و خروجی‌های ناقص آن‌ها را حذف می‌کند.",
      }),
    keepRunning: "ادامهٔ اجرا",
    stopAndQuit: (n) => plural(n, { one: "توقف کار و خروج", other: "توقف کارها و خروج" }),
    stoppingJobs: "در حال توقف کارها و پاک‌سازی…",
    stoppingForge: `در حال توقف ${iso("Dump Forge")}…`,
    quitting: `در حال خروج از ${iso("PS5 Dump Forge")}…`,
    couldntStop: `توقف ${iso("Dump Forge")} ممکن نشد`,
    close: "بستن",
    tryAgain: "تلاش مجدد",
    stopped: `${iso("Dump Forge")} متوقف شد`,
    startAgain: (ps5) =>
      ps5
        ? `برای ادامه، دوباره کاشی ${iso("Dump Forge")} را در ${iso("PS5")} باز کنید.`
        : `برای ادامه، دوباره دستور ${iso("ps5-dump-forge serve")} را اجرا کنید.`,
    confirmStop: (web) => (web ? `توقف ${iso("Dump Forge")}؟` : `خروج از ${iso("PS5 Dump Forge")}؟`),
    stopNote: (web, ps5) =>
      !web
        ? "هیچ کاری در حال اجرا نیست."
        : ps5
          ? `برای شروع دوباره، کاشی ${iso("Dump Forge")} را در ${iso("PS5")} باز کنید.`
          : `برای شروع دوباره، دستور ${iso("ps5-dump-forge serve")} را دوباره اجرا کنید.`,
    peerBusy: "یک دستگاه جفت‌شده در حال خواندن یا نوشتن فایل‌ها روی این رایانه است. خروج، انتقال آن را متوقف می‌کند.",
    quit: "خروج",
    github: (name) => `${iso(name)} در ${iso("GitHub")}`,
    queued: "در صف",
    progress: (percent, left) => (left ? `${num(percent)}% انجام شد، ${rtlIso(left)} مانده` : `${num(percent)}% انجام شد`),
  },
  // build/ (Build's convert settings and checks)
  convert: {
    targetFormat: "فرمت",
    alreadyFolder: "منبع از قبل پوشه است",
    patchBlocked: "ساخت ممکن نیست: این یک بستهٔ پچ است و فقط شامل تغییرات به‌روزرسانی است. آن را در «ویرایش» باز کنید تا فایل‌هایش را استخراج کنید.",
    openInEdit: "باز کردن در «ویرایش»",
    noContentId: `ساخت به‌صورت ${iso("FPKG")} ممکن نیست: ${iso("param.json")} این بازی شناسهٔ محتوا ندارد که برای بسته لازم است.`,
    blocked: (first, more) =>
      `ساخت ممکن نیست: ${iso(first)}${more > 0 ? ` (و ${count(more, "مورد دیگر")}، ببینید «منبع»)` : ""}.`,
    amprIndex: (state) =>
      `${state === "stale" ? `${iso("ampr_emu.index")} فایل‌های این بازی را فهرست نمی‌کند` : state === "damaged" ? `${iso("ampr_emu.index")} قابل خواندن نیست` : `این بازی ${iso("ampr_emu.index")} ندارد`}: تبدیل یک فهرست جدید می‌نویسد.`,
    removeBackport: "حذف بک‌پورت",
    removeHint: (libs, emulators, other) =>
      emulators.length === 0
        ? other
          ? `کنار گذاشتن ${count(libs, "کتابخانهٔ بک‌پورت")} از ${iso("fakelib/")}؛ کتابخانه‌های ${iso("homebrew")} دیگر باقی می‌مانند.`
          : `کنار گذاشتن ${count(libs, "کتابخانهٔ بک‌پورت")} از ${iso("fakelib/")}.`
        : `کنار گذاشتن ${count(libs, "کتابخانهٔ بک‌پورت")} از ${iso("fakelib/")}؛ ${emulators.length === 1 ? "شبیه‌ساز" : "شبیه‌سازها"} (${iso(emulators.join(", "))})${other ? ` و کتابخانه‌های ${iso("homebrew")} دیگر` : ""} ${emulators.length === 1 && !other ? "باقی می‌ماند" : "باقی می‌مانند"}.`,
    cantRemove: (why) => `حذف بک‌پورت ممکن نیست: ${iso(why)}`,
    build: "ساخت",
    likelyFail: (fmt) => (
      <>
        احتمال شکست در قالب <b>{iso(fmt)}</b> وجود دارد: نام فایل‌های فهرست‌شده در «منبع» را نمی‌پذیرد.
      </>
    ),
    collides: "یک کار قبلاً در حال نوشتن این فایل است: ساخت دوباره ناموفق خواهد شد. نامی دیگر انتخاب کنید.",
    already: (fmt) => (
      <>
        این بازی قبلاً به‌صورت <b>{iso(fmt)}</b> در حال ساخت است؛ ساخت دوباره یک نسخهٔ دوم می‌سازد.
      </>
    ),
  },
  // Settings.tsx: language, notifications
  formats: {
    language: "زبان",
    system: "سیستم",
    notifications: "اعلان هنگام پایان کار",
    notificationsHint: "روی کنسول هنگام پایان کار ساخت، بسته‌بندی یا انتقال نمایش داده می‌شود.",
    notificationsFailed: "تغییر اعلان‌ها ممکن نشد.",
  },
  // Edit.tsx
  edit: {
    details: "جزئیات",
    deleting: "در حال حذف منبع",
    delete: "حذف منبع",
    deleted: "حذف شد",
    filter: "صافی بر اساس مسیر",
    filterLabel: "صافی فایل‌ها بر اساس مسیر",
    firstOf: (max, n) => `${num(max)} مورد اول از ${num(n)}`,
    fileCount: (n) => count(n, "فایل"),
    noMatch: (f) => `هیچ فایلی با «${iso(f)}» مطابقت ندارد.`,
    noListing: "نمایش فهرست فایل‌های آرشیو پشتیبانی نمی‌شود.",
    noParam: `${iso("sce_sys/param.json")} وجود ندارد.`,
    reader: "خواننده",
    leftovers: "فایل‌ها و پوشه‌های باقی‌مانده",
    found: (n) => plural(n, { one: "یک مورد یافت شد", other: `${num(n)} مورد یافت شد` }),
    leftoversNote: (app) =>
      `خروجی‌های ناقص، معمولاً از کارهای ناتمام. فقط مواردی را حذف کنید که می‌شناسید و فقط زمانی که هیچ کاری در حال اجرا نیست؛ ${iso(app)} هرگز آن‌ها را خودکار حذف نمی‌کند.`,
    checked: (n) => `پوشه‌های بررسی‌شده (${num(n)})`,
    facts: "اطلاعات بازی",
    explorer: "فایل‌های بازی",
    howTitle: "این قابلیت چگونه کار می‌کند",
    how: (app) => [
      `یک **پوشهٔ بازی** یا **تصویر** را باز کنید و آن را مانند پوشه‌ای روی فلش ${iso("USB")} تغییر دهید: **فایل‌ها را اضافه و جایگزین کنید** (آن‌ها را بکشید یا از «افزودن» استفاده کنید)، **نام آن‌ها را تغییر دهید و حذف کنید**.`,
      `هیچ چیز **تا زمانی که «اعمال» را فشار ندهید** تغییر نمی‌کند: تغییرات شما اینجا انباشته می‌شود، سپس ${iso(app)} آن‌ها را یک‌باره مستقیماً در تصویر یا پوشه می‌نویسد و نتیجه را بررسی می‌کند. **این یک درایو سوار‌شده نیست**: ${iso(app)} تغییرات شما را پیگیری می‌کند و خودش آن‌ها را اعمال می‌کند.`,
      `وقتی تغییرات جا شوند، **مستقیماً در تصویر** نوشته می‌شوند؛ وقتی جا نشوند (فضای داخل باقی نمانده یا فرمت آن‌ها را نمی‌پذیرد)، ${iso(app)} کنار آن تصویری جدید با تغییرات شما می‌سازد و پس از بررسی، آن را جایگزین می‌کند. در هر صورت، اگر مشکلی پیش بیاید، تصویر دست‌نخورده باقی می‌ماند.`,
      "آرشیو‌ها قابل مرور هستند اما قابل ویرایش نیستند.",
    ],
    location: "موقعیت در بازی",
    root: "بازی",
    up: "بالا",
    upTip: "یک پوشه به بالا",
    name: "نام",
    size: "اندازه",
    actions: "عملیات",
    items: (n) => count(n, "مورد"),
    inFolder: (dirs, files) => `${count(dirs, "پوشه")}، ${count(files, "فایل")}`,
    matches: (n) => count(n, "نتیجه"),
    emptyFolder: "این پوشه خالی است.",
    open: (name) => `باز کردن ${iso(name)}`,
    archiveNote: "آرشیو‌ها قابل مرور هستند اما قابل ویرایش نیستند. ابتدا از آن‌ها یک پوشه یا تصویر بسازید تا بتوانید تغییرش دهید.",
    rebuildTimePkg: (t) => `بازسازی کامل بازی، آن را دوباره فشرده می‌کند: حدود ${rtlIso(t)} با سرعت ${iso("~26 MB/s")} روی ${iso("PS5")} (روی رایانه سریع‌تر). برای رد کردن این مرحله، به‌جای آن یک نسخهٔ بدون بسته‌بندی ویرایش کنید.`,
    rebuildTimePs5: (t) => `بازسازی کل تصویر، آن را دوباره می‌نویسد (حدود ${rtlIso(t)} روی این ${iso("PS5")}).`,
    rebuildTimeHost: (t) => `بازسازی کل تصویر، آن را دوباره می‌نویسد (حدود ${rtlIso(t)} روی این رایانه).`,
    rebuildTimeAny: (t) => `بازسازی کل تصویر، آن را دوباره می‌نویسد (حدود ${rtlIso(t)} روی ${iso("PS5")}).`,
    nasNote: `بازی‌های روی ${iso("NAS")} قابل مرور و استخراج هستند اما قابل ویرایش نیستند. ابتدا آن را روی این دستگاه بسازید یا استخراج کنید تا بتوانید تغییرش دهید.`,
    ps4Note: `فرادادهٔ ${iso("Sony")} فقط برای بازی‌های ${iso("PS5")} است.`,
    patchNote: "این یک بستهٔ پچ است و فقط شامل تغییرات به‌روزرسانی است. فایل‌هایی که به‌طور کامل در آن هستند فهرست می‌شوند؛ قابل مرور و استخراج‌اند اما قابل ویرایش نیستند.",
    peerNote: `بازی‌های روی ${iso("Forge")} دیگر قابل مرور و استخراج‌اند اما قابل ویرایش نیستند. ابتدا آن را روی این دستگاه بسازید یا استخراج کنید.`,
    addFiles: "افزودن فایل",
    addFolder: "افزودن پوشه",
    pickAddFiles: "انتخاب فایل‌ها برای افزودن",
    pickAddFolder: "انتخاب پوشه برای افزودن",
    peerRoot: "نمی‌توان کل دستگاه را افزود: یک پوشهٔ داخل آن را انتخاب کنید.",
    renameItem: (name) => `تغییر نام ${iso(name)}`,
    removeItem: (name) => `حذف ${iso(name)}`,
    renameTip: `تغییر نام (${iso("F2")})`,
    removeTip: `حذف (کلید ${iso("Delete")})`,
    removeTipMac: `حذف (${iso("fn+Delete")})`,
    extractItem: (name) => `استخراج ${iso(name)}`,
    extractTip: "کپی آن در پوشه‌ای که انتخاب می‌کنید",
    extractFolder: "استخراج پوشه",
    extractFolderTip: "کپی پوشهٔ نمایش‌داده‌شده در پوشه‌ای که انتخاب می‌کنید",
    extractGameTip: "کپی کل بازی در پوشه‌ای که انتخاب می‌کنید",
    extractNotOnDisk: "این پوشه فقط در تغییرات در انتظار شما وجود دارد: برای استخراج آن، تغییرات را اعمال کنید.",
    pickExtract: "انتخاب مقصد استخراج",
    extractPending: "فایل‌ها را همان‌طور که اکنون هستند، بدون تغییرات در انتظار شما، استخراج می‌کند.",
    nameEmpty: "نامی وارد کنید.",
    nameBad: `نام نمی‌تواند ${iso("/")} یا ${iso("\\")} داشته باشد یا ${iso(".")} یا ${iso("..")} باشد`,
    nameTaken: (name) => `${iso(name)} اینجا از قبل وجود دارد.`,
    markNew: "جدید",
    markReplaced: "جایگزین‌شده",
    markRenamed: "با نام جدید",
    wasAt: (path) => `قبلاً در ${iso(path)}`,
    sizeLater: "بیشتر از آنچه قابل فهرست‌کردن بود: بقیه هنگام اعمال تغییرات خوانده می‌شود",
    dropInto: (folder) => `برای افزودن به ${iso(folder)} رها کنید`,
    droppedGone: (path) => `${iso(path)}: فایل رها‌شده دیگر وجود ندارد`,
    pending: (n) =>
      plural(n, { one: "یک تغییر هنوز اعمال نشده", other: `${num(n)} تغییر هنوز اعمال نشده` }),
    undo: "بازگردانی",
    undoTip: "بازگردانی آخرین عملیات با همهٔ تغییرات آن",
    discard: "صرف‌نظر از همه",
    discardTip: "فراموش کردن همهٔ تغییرات اعمال‌نشده",
    discardTitle: (n) =>
      plural(n, { one: "صرف‌نظر از یک تغییر؟", other: `صرف‌نظر از همهٔ تغییرات (${num(n)})؟` }),
    discardText: "آن‌ها فراموش می‌شوند و هیچ چیز در بازی تغییر نمی‌کند. این عمل قابل بازگردانی نیست.",
    discardNo: "خیر",
    changesList: "تغییرات، به ترتیب",
    willNotApply: (n) =>
      plural(n, {
        zero: `${num(n)} تغییر به همین شکل اعمال نمی‌شود.`,
        one: "یک تغییر به همین شکل اعمال نمی‌شود. آن را بازگردانی کنید یا همه را صرف‌نظر کنید.",
        other: `${num(n)} تغییر به همین شکل اعمال نمی‌شوند. آن‌ها را بازگردانی کنید یا همه را صرف‌نظر کنید.`,
      }),
    opAdd: (to) => <>افزودن {node(to)}</>,
    opAddFolder: (to) => <>افزودن پوشهٔ {node(to)}</>,
    opDelete: (path) => <>حذف {node(path)}</>,
    opRename: (from, to) => <>تغییر نام {node(from)} به {node(to)}</>,
    opMkdir: (path) => <>پوشهٔ جدید {node(path)}</>,
    opFrom: (src) => <>از {node(src)}</>,
    whyInvalid: (path) => <>{node(path)} یک مسیر معتبر در بازی نیست.</>,
    whyMissing: (path) => <>{node(path)} در بازی وجود ندارد.</>,
    whyExists: (path) => <>{node(path)} از قبل وجود دارد.</>,
    whyFile: (path) => <>{node(path)} یک فایل است.</>,
    whyFolder: (path) => <>{node(path)} یک پوشه است.</>,
    whyInto: (path) => <>{node(path)} نمی‌تواند به داخل خودش منتقل شود.</>,
    conflictTitle: (n) =>
      plural(n, {
        zero: `${num(n)} مورد اینجا از قبل وجود دارد`,
        one: "یک مورد اینجا از قبل وجود دارد",
        other: `${num(n)} مورد اینجا از قبل وجود دارند`,
      }),
    conflictIn: (folder) => <>در {node(folder)}:</>,
    conflictText:
      "جایگزینی، موارد جدید را جایگزین آن‌ها می‌کند: پس از اعمال تغییرات، محتوای قدیمی برای همیشه از بین می‌رود و یک فایل خراب می‌تواند از راه‌اندازی بازی جلوگیری کند. پوشه‌ای که روی پوشه‌ای دیگر افزوده می‌شود با آن ادغام می‌شود و فایل‌های هم‌نام آن جایگزین می‌شوند.",
    replace: "جایگزینی",
    skip: "رد کردن",
    cancel: "لغو",
    modeLabel: "روش اعمال",
    checking: "در حال بررسی روش اعمال تغییرات",
    nothingToChange: "هیچ چیزی برای تغییر نیست: بازی همان‌طور باقی می‌ماند.",
    checkFailed: "بررسی تغییرات ممکن نشد:",
    checkAgain: "بررسی دوباره",
    inPlace: "در همان‌جا",
    rebuild: "بازسازی",
    rebuildNeeded: "بازسازی لازم است",
    cantApply: "اعمال ممکن نیست",
    changedDirectly: "تغییر مستقیم",
    folderText: "مستقیماً در پوشه نوشته می‌شود.",
    inPlaceText: "در تصویر نوشته می‌شود.",
    inPlaceNeeds: (need, free) => `در تصویر نوشته می‌شود؛ برای آن به ${iso(need)} فضای آزاد از ${iso(free)} موجود نیاز است.`,
    noRoom: (need, free) => `تغییرات به ${iso(need)} نیاز دارند، اما تصویر فقط ${iso(free)} فضای آزاد دارد.`,
    alwaysRebuilt: `تصاویر ${iso("ffpfsc")} و ${iso("FPKG")} همیشه بازسازی می‌شوند.`,
    rebuildText: "تصویری جدید کنار آن نوشته می‌شود و پس از صحت‌سنجی جایگزین آن می‌شود.",
    rebuildNeeds: (need, free) =>
      `تصویری جدید کنار آن نوشته می‌شود (حدود ${iso(need)} فضای آزاد لازم است و ${iso(free)} آزاد است) و پس از صحت‌سنجی جایگزین آن می‌شود.`,
    keepText: "تصویری جدید در خروجی زیر نوشته می‌شود و نسخهٔ اصلی همان‌طور می‌ماند.",
    keepNeeds: (need, free) =>
      `تصویری جدید در خروجی زیر نوشته می‌شود (حدود ${iso(need)} فضای آزاد لازم است و ${iso(free)} آزاد است) و نسخهٔ اصلی همان‌طور می‌ماند.`,
    uploadLater: (n) =>
      plural(n, {
        zero: `${num(n)} فایل از این مرورگر پس از بارگذاری و هنگام فشار «اعمال»، بررسی می‌شود.`,
        one: "یک فایل از این مرورگر پس از بارگذاری و هنگام فشار «اعمال»، بررسی می‌شود.",
        other: `${num(n)} فایل از این مرورگر پس از بارگذاری و هنگام فشار «اعمال»، بررسی می‌شوند.`,
      }),
    decidedOnApply: (n) =>
      plural(n, {
        one: "تغییرات دیگر به فایل این مرورگر وابسته‌اند، بنابراین روش اعمال آن‌ها پس از بارگذاری و هنگام فشار «اعمال» تعیین می‌شود.",
        other: `تغییرات دیگر به ${num(n)} فایل این مرورگر وابسته‌اند، بنابراین روش اعمال آن‌ها پس از بارگذاری و هنگام فشار «اعمال» تعیین می‌شود.`,
      }),
    sourceLocked: "تغییرات این بازی در حال اعمال شدن است. پس از پایان کار، منبع دیگری انتخاب کنید.",
    notOpened: (path) => <>{node(path)} باز نشد: تغییرات این بازی در حال اعمال شدن است. پس از پایان کار دوباره آن را باز کنید.</>,
    apply: "اعمال",
    applyTip: "اعمال همهٔ تغییرات فهرست‌شده در اینجا",
    applyChanges: (n) => (n === 0 ? "اعمال تغییرات" : `اعمال ${count(n, "تغییر")}`),
    noChanges: "هنوز تغییری نیست.",
    pickFirst: "ابتدا یک بازی انتخاب کنید.",
    applyTitle: (n) => plural(n, { one: "اعمال یک تغییر؟", other: `اعمال ${num(n)} تغییر؟` }),
    applyInPlace: (name) => <>آن‌ها مستقیماً در {node(name)} نوشته می‌شوند. پس از انجام، امکان بازگردانی نیست.</>,
    applyRebuild: (name) => (
      <>تصویری جدید با تغییرات شما کنار {node(name)} نوشته و صحت‌سنجی می‌شود، سپس جایگزین آن می‌شود. پس از جایگزینی تصویر، امکان بازگردانی نیست.</>
    ),
    keepOriginal: "نگه‌داشتن اصل",
    applyKeep: (out, name) => <>تصویری جدید با تغییرات شما در {node(out)} نوشته و صحت‌سنجی می‌شود. {node(name)} همان‌طور که هست می‌ماند.</>,
    closeImage: "اگر بازی از این تصویر اجرا می‌شود، ابتدا آن را ببندید.",
    closeFolder: "اگر بازی از این پوشه اجرا می‌شود، ابتدا آن را ببندید.",
    applyRestores: "ویرایش قبلی این تصویر ناتمام مانده بود: تصویر ابتدا به حالت قبلی بازگردانده می‌شود.",
    uploadingFile: (i, n) => `بارگذاری فایل ${num(i)} از ${num(n)}`,
    uploading: (i, n, sent, total) => `بارگذاری فایل ${num(i)} از ${num(n)}: ${iso(sent)} از ${iso(total)}`,
    uploadLabel: "بارگذاری",
    uploadCancelled: "بارگذاری لغو شد. هیچ چیز در بازی تغییر نکرد.",
    applyRunning: "تغییرات در حال اعمال شدن است. ویرایش تا پایان کار منتظر می‌ماند (ببینید «صف»).",
    applyFailed: "تغییرات اعمال نشد:",
    applyRefused: "تغییرات نمی‌توانند به این روش اعمال شوند:",
    interrupted: "ویرایش قبلی این تصویر ناتمام مانده بود. تصویر قبل از بررسی یا اعمال تغییرات بعدی شما به حالت قبلی بازگردانده می‌شود.",
  },
  // JobList.tsx
  jobs: {
    jobs: "کارها",
    pending: (n) => plural(n, { one: "یک کار در حال اجرا یا در صف", other: `${num(n)} کار در حال اجرا یا در صف` }),
    allFinished: "همه انجام شدند",
    stages: {
      scan: "در حال خواندن منبع",
      preflight: "در حال بررسی",
      check: "در حال بررسی",
      plan: "در حال برنامه‌ریزی",
      compress: "در حال فشرده‌سازی",
      write: "در حال نوشتن",
      measure: "در حال اندازه‌گیری بسته‌ها",
      pack: "در حال بسته‌بندی",
      verify: "در حال صحت‌سنجی",
      finalize: "در حال اتمام",
      install: "در حال نصب",
    },
    steps: {
      scan: "خواندن",
      preflight: "بررسی",
      check: "بررسی",
      plan: "برنامه‌ریزی",
      compress: "فشرده‌سازی",
      write: "نوشتن",
      measure: "اندازه‌گیری",
      pack: "بسته‌بندی",
      verify: "صحت‌سنجی",
      finalize: "اتمام",
      install: "نصب",
    },
    stepsLabel: "مراحل",
    stepDone: (s) => `${localizedText(s)}، انجام شد`,
    stepFailed: (s) => `${localizedText(s)}، ناموفق`,
    stepLater: (s) => `${localizedText(s)}، هنوز شروع نشده`,
    packingWriting: "بسته‌بندی و نوشتن",
    rate: { read: "خواندن", compress: "فشرده‌سازی", pack: "بسته‌بندی", write: "نوشتن" },
    showPath: "نمایش مسیر",
    showFinder: `نمایش در ${iso("Finder")}`,
    showExplorer: `نمایش در ${iso("Explorer")}`,
    showFolder: "نمایش در پوشه",
    packTag: {
      lz4Pack: (level) => `بسته‌بندی ${iso("LZ4")} · ${rtlIso(level)}`,
      lz4Unpack: `خروج از بسته‌بندی ${iso("LZ4")}`,
      zstdPack: (level) => `بسته‌بندی ${iso("ZSTD")} · ${rtlIso(level)}`,
      level: (n) => `سطح ${num(n)}`,
      zstdUnpack: `خروج از بسته‌بندی ${iso("ZSTD")}`,
      withRules: (tag) => `${rtlIso(tag)} · قواعد سفارشی`,
    },
    edit: "ویرایش",
    editRebuild: "ویرایش · بازسازی",
    transfer: "انتقال",
    dlc: (n) => `${iso("DLC")} · ${num(n)}`,
    extract: "استخراج",
    job: (id) => `کار ${num(id)}`,
    done: "انجام‌شده",
    cancelled: "لغو شد",
    failed: "ناموفق",
    cancelling: "در حال لغو…",
    queued: "در صف",
    held: "نگه‌داشته‌شده",
    dismiss: "بستن",
    retry: "تلاش مجدد",
    editRetry: "ویرایش و تلاش مجدد",
    checkedOk: (files) => `${files} بررسی شد، بدون مشکل`,
    checkedProblems: (files, n) => `${files} بررسی شد، ${count(n, "مشکل")}`,
    readOnly: (files) => `${files} خوانده شد، چیزی نوشته نشد`,
    retrying: "در حال شروع",
    stopJob: "توقف کار؟",
    cancel: "لغو",
    stopHint: "برای توقف، دوباره «توقف کار؟» را طی 4 ثانیه فشار دهید.",
    remoteLabel: (name, device) => `${iso(name)}، کاری روی ${iso(device)}`,
    remoteTitle: (device) => `روی ${iso(device)} اجرا می‌شود و از فایل‌های این دستگاه استفاده می‌کند: اینجا فقط می‌توانید آن را لغو کنید`,
    from: "از ",
    left: (d) => `${rtlIso(d)} مانده`,
    stepLeft: (d) => `${rtlIso(d)} مانده در این مرحله`,
    inStep: (time) => `${iso(time)} در این مرحله`,
    outputPath: "مسیر خروجی",
    sourceDeleted: (v) => `منبع حذف شد: ${iso(v)}`,
    sourceKept: (v) => `منبع نگه داشته شد: ${iso(v)}`,
    sourcePartlyDeleted: (v) => `منبع تا حدی حذف شد: ${iso(v)}`,
    checks: "بررسی‌ها",
    verifiedPlain: (n) =>
      plural(n, {
        zero: `صحت‌سنجی شده: ${num(n)} بررسی با موفقیت انجام شد`,
        one: "صحت‌سنجی شده: یک بررسی با موفقیت انجام شد",
        other: `صحت‌سنجی شده: ${num(n)} بررسی با موفقیت انجام شدند`,
      }),
    verifiedFull: (n) => `صحت‌سنجی کامل با موفقیت انجام شد: ${count(n, "بررسی")}`,
    verifiedFast: (n) => `صحت‌سنجی سریع با موفقیت انجام شد: ${count(n, "بررسی")}`,
    coverage: (checked, total, n) => `در ${count(n, "نمونه")}، ${iso(checked)} از ${iso(total)} بررسی شد`,
    cantBuild: "ساخت این بازی ممکن نیست:",
    cantEdit: "اعمال تغییرات ممکن نیست:",
    cantExtract: "استخراج ممکن نیست:",
    cantTransfer: "انتقال ممکن نیست:",
    cantBuildAs: (f) => (
      <>
        ساخت این بازی به‌صورت <b>{iso(f)}</b> ممکن نیست:
      </>
    ),
    log: (n) => `گزارش (${num(n)})`,
    logLabel: "گزارش",
  },
  // Storage text shared by Files.tsx, Packages.tsx, Edit.tsx and common.tsx (FreeSpace)
  library: {
    cantDelete: "حذف ممکن نیست:",
    storageTip: `فضای آزاد حافظهٔ داخلی کنسول (${iso("/data")})`,
    free: (free, total) => (
      <>
        <b>{iso(free)}</b> از {iso(total)} آزاد است
      </>
    ),
    deleting: (n) => `در حال حذف ${iso(n)}`,
  },
  // Storage.tsx, Files.tsx: the Storage tab (the File explorer)
  storage: {
    title: "مدیر فایل",
    roots: "درایو‌ها",
    location: "موقعیت",
    folders: "پوشه‌ها",
    up: "بالا",
    upTip: "یک پوشه به بالا",
    refresh: "تازه‌سازی",
    filter: "صافی بر اساس نام",
    filterLabel: "صافی این پوشه بر اساس نام",
    inFolder: (dirs, files) => `${count(dirs, "پوشه")}، ${count(files, "فایل")}`,
    matches: (n) => count(n, "نتیجه"),
    firstOf: (max, n) => `${num(max)} مورد اول از ${num(n)}`,
    truncated: "این پوشه بیش از 10,000 مورد دارد: فقط 10,000 مورد اول فهرست می‌شوند.",
    name: "نام",
    size: "اندازه",
    emptyFolder: "این پوشه خالی است.",
    noMatch: (f) => `هیچ چیزی اینجا با «${iso(f)}» مطابقت ندارد.`,
    noRoots: "هیچ درایوی برای مرور در دسترس نیست.",
    cantList: "باز کردن این پوشه ممکن نیست:",
    link: "پیوند",
    linkTip: "پیوند: قابل باز کردن است، اما اینجا نمی‌توان نامش را تغییر داد، منتقل یا حذف کرد",
    mounted: "سوارشده",
    mountedTip: `توسط ${iso("ShadowMount+")} سوار شده است: بازی را متوقف کنید و ${iso("ShadowMount+")} را خاموش کنید تا بتوان آن را حذف، تغییر نام یا منتقل کرد`,
    mountedNote: `تصاویر با برچسب «سوارشده» توسط ${iso("ShadowMount+")} استفاده می‌شوند: بازی را متوقف کنید و ${iso("ShadowMount+")} را خاموش کنید تا بتوانید آن‌ها را حذف، تغییر نام یا منتقل کنید.`,
    open: (n) => `باز کردن ${iso(n)}`,
    more: (n) => `عملیات بیشتر برای ${iso(n)}`,
    rename: (n) => `تغییر نام ${iso(n)}`,
    renameTip: `تغییر نام (${iso("F2")})`,
    move: (n) => `انتقال ${iso(n)}`,
    moveTip: "انتقال به پوشهٔ دیگر",
    moveTitle: (n) => `انتقال ${iso(n)} به`,
    remove: (n) => `حذف ${iso(n)}`,
    removeTip: `حذف (کلید ${iso("Delete")})`,
    removeTipMac: `حذف (${iso("fn+Delete")})`,
    cantDelete: "حذف ممکن نیست:",
    cantRename: "تغییر نام ممکن نیست:",
    cantMove: "انتقال ممکن نیست:",
    sameFolder: "از قبل در همان پوشه است.",
    deleted: (path) => `${iso(path)} حذف شد`,
    renamed: (path) => `تغییر نام به ${iso(path)}`,
    moved: (path) => `به ${iso(path)} منتقل شد`,
    devices: "دستگاه‌ها",
    thisDevice: "این دستگاه",
    otherDevice: "انتقال به پوشهٔ دیگر فقط روی یک دستگاه انجام می‌شود: برای کپی بین دستگاه‌ها از صفحهٔ «انتقال» استفاده کنید.",
    loadingDevices: "در حال بارگذاری دستگاه‌ها",
    noDeviceHint: `برای مدیریت فایل‌هایش اینجا، یک ${iso("PS5")} یا رایانه را جفت کنید یا یک ${iso("NAS")} اضافه کنید.`,
    openConnect: "باز کردن «اتصال»",
    dropMove: (folder) => `برای انتقال به ${iso(folder)} رها کنید`,
    cantCopy: "کپی ممکن نیست:",
    copyNoFolder: "ابتدا یک پوشه روی آن دستگاه باز کنید.",
    copyOne: (name, to) => `در حال کپی ${iso(name)} به ${iso(to)}. انتقال در «صف» فهرست شده است.`,
    copyMany: (n, to) => `در حال کپی ${count(n, "مورد")} به ${iso(to)}. انتقال در «صف» فهرست شده است.`,
  },
  // build/ (Build's pack settings and checks), JobList.tsx's pack tags
  pack: {
    help: "بسته‌بندی چگونه کار می‌کند",
    patch: "نمی‌توان یک بستهٔ پچ را بسته‌بندی کرد.",
    additionalContent: `نمی‌توان محتوای اضافی (بدون ${iso("eboot.bin")}) را بسته‌بندی کرد.`,
    levels: { fast: "سریع", medium: "متوسط", max: "حداکثر" },
    levelNotes: {
      zstd: {
        fast: { text: `${iso("ZSTD 5")}. سریع، با اندازهٔ خوب. پیش‌فرض.` },
        medium: { text: `${iso("ZSTD 9")}. کوچک‌تر، کندتر.` },
        max: { text: `${iso("ZSTD 19")}. کوچک‌ترین؛ بسیار کندتر و حافظهٔ بیشتر.` },
      },
      lz4: {
        fast: { text: `پیش‌فرض ${iso("LZ4")}. سریع‌ترین. پیش‌فرض.` },
        medium: { text: `${iso("LZ4 HC 9")}. کوچک‌تر، کندتر.` },
        max: { text: `${iso("LZ4 HC 12")}. کوچک‌ترین، کندترین.` },
      },
    },
    freshIndex: (state) =>
      `${state === "stale" ? `${iso("ampr_emu.index")} قدیمی است` : state === "damaged" ? `${iso("ampr_emu.index")} خراب است` : `${iso("ampr_emu.index")} وجود ندارد`}: بسته‌بندی یک فهرست جدید می‌نویسد.`,
    rules: {
      title: `قواعد سفارشی (${iso("TOML")})`,
      titleWith: (name) => `قواعد سفارشی (${iso("TOML")}): ${iso(name)}`,
      info: `یک نمایهٔ راهبرد بسته‌بندی در قالب ${iso("ampr_pack.py")} متعلق به ${iso("ampr_emu")} و ${iso("Lazy_AMPR")} تعیین می‌کند کدام فایل‌ها بسته‌بندی و کدام جدا بمانند. آخرین قاعدهٔ مطابقت‌یافته اعمال می‌شود؛ فایل‌های سیستم همیشه جدا می‌مانند.`,
      warn: "قواعد نادرست می‌توانند باعث شوند بازی راه‌اندازی نشود. یک نسخه نگه دارید.",
      pickTitle: `راهبرد بسته‌بندی (فایل ${iso("TOML")})`,
      clear: "پاک کردن",
    },
  },
  // PackHelp.tsx
  packHelp: {
    title: "بسته‌بندی چگونه کار می‌کند",
    close: "بستن",
    body: () => (
      <>
        <h3>{iso("ZSTD")}</h3>
        <ol>
          <li>دارایی‌های بازی را در حجم‌های {iso("ZSTD")}، در یک پوشه یا تصویر، بسته‌بندی می‌کند.</li>
          <li><b>سریع</b> ({iso("ZSTD 5")}) سریع است؛ <b>متوسط</b> ({iso("9")}) و <b>حداکثر</b> ({iso("19")}) کوچک‌تر و کندترند.</li>
          <li>برای بازی بسته‌بندی‌شده با {iso("ZSTD")}، انتخاب <b>هیچ</b> آن را از بسته‌بندی خارج می‌کند: فایل‌های عادی بازمی‌گردند.</li>
        </ol>

        <h3>{iso("LZ4")}</h3>
        <ol>
          <li><b>ممکن است برخی بازی‌ها راه‌اندازی نشوند.</b> یک نسخه نگه دارید.</li>
          <li>در حجم‌های {iso("LZ4")}، در یک پوشه یا تصویر بسته‌بندی می‌کند: <b>سریع</b> ({iso("LZ4")})، <b>متوسط</b> ({iso("HC 9")})، <b>حداکثر</b> ({iso("HC 12")}).</li>
          <li>روی {iso("ampr-emu-ng")} اجرا می‌شود، همان‌طور که بسته‌های {iso("ZSTD")} این‌گونه‌اند.</li>
          <li>برای بازی بسته‌بندی‌شده با {iso("LZ4")}، انتخاب <b>هیچ</b> آن را از بسته‌بندی خارج می‌کند.</li>
        </ol>

        <h3>{iso("ampr-emu-ng")}</h3>
        <ol>
          <li>تنها محیط اجرایی {iso("AMPR")} که {iso("Forge")} همراه دارد. بسته‌های {iso("ZSTD")} و {iso("LZ4")} را می‌خواند؛ بسته‌بندی آن را در {iso("fakelib/")} نصب می‌کند.</li>
          <li>ساخت، {iso("ampr_emu")} بازی را با آن جایگزین می‌کند، مگر اینکه «تنظیمات» {iso("ampr_emu")} را نگه دارد. {iso("FPKG")} محیط اجرایی ندارد: بارگذار کنسول آن را فراهم می‌کند.</li>
          <li>به‌روزرسانی {iso("fakelib")} در {iso("ShadowMount+")} را خاموش کنید، وگرنه محیط اجرایی جایگزین می‌شود و بازی نمی‌تواند بسته‌هایش را بخواند.</li>
        </ol>

        <h3>راهبرد بسته‌بندی</h3>
        <ol>
          <li><b>همه‌چیز را جز فایل‌های سیستم بسته‌بندی کن</b> ({iso("ZSTD")} و {iso("LZ4")}: همهٔ فایل‌ها جز {iso("eboot.bin")}، فایل‌های اجرایی و ماژول‌ها، {iso("sce_sys")}، {iso("sce_module")}، {iso("fakelib")} و فایل‌های {iso(".ini")} ({iso("dlc_emu.ini")} قابل ویرایش باقی می‌ماند)؛ {iso("ampr-emu-ng")} بقیه را، شامل صدا و ویدیو، ارائه می‌کند.</li>
          <li>هنگام بسته‌بندی، زیر <b>قواعد سفارشی ({iso("TOML")})</b>، یک نمایه در قالب {iso("ampr_pack.py")} و {iso("Lazy_AMPR")} روی این دستگاه یا دستگاه دیگر انتخاب کنید.</li>
          <li>آخرین قاعدهٔ مطابقت‌یافته اعمال می‌شود؛ فایل‌های سیستم همیشه جدا می‌مانند. قواعد نادرست می‌توانند باعث شوند بازی راه‌اندازی نشود.</li>
        </ol>
      </>
    ),
  },
  // Picker.tsx
  picker: {
    devices: "دستگاه‌ها",
    thisDevice: "این دستگاه",
    gameFolder: "پوشهٔ بازی",
    imageFile: "تصویر یا آرشیو",
    builtIn: "انتخاب‌گر داخلی",
    builtInHint: `دستگاه‌های جفت‌شده، ${iso("NAS")}، نشانک‌ها`,
    drives: "درایو‌ها",
    location: "موقعیت",
    parent: "پوشهٔ پدر",
    allDrives: "همهٔ درایو‌ها",
    truncated: (n) =>
      plural(n, { one: "فقط اولین مورد نمایش داده می‌شود.", other: `فقط ${num(n)} مورد اول نمایش داده می‌شوند.` }),
    loading: "در حال بارگذاری",
    noDrives: "هیچ درایوی یافت نشد.",
    noFolders: "اینجا پوشه‌ای نیست.",
    noImages: `اینجا پوشه، تصویر ${iso("PS5")} یا آرشیوی نیست.`,
    noFiles: (ext) => `اینجا پوشه یا فایل‌های ${dottedFa(ext)} وجود ندارد.`,
    chooseFiles: (n) => (n === 0 ? "انتخاب فایل‌ها" : `انتخاب ${count(n, "فایل")}`),
    nothing: "اینجا پوشه یا فایلی نیست.",
    cantList: "باز کردن این پوشه ممکن نیست:",
    cancel: "لغو",
    chooseFolder: "انتخاب این پوشه",
    netOnlyHere: `آرشیو‌ها و ${iso("FPKG")} فقط از همین دستگاه باز می‌شوند.`,
  },
  // bookmarks.tsx: the bookmarked folders (Transfer and the File explorer)
  bookmarks: {
    label: "نشانک‌ها",
    add: "نشانک‌گذاری این پوشه",
    remove: "حذف نشانک",
    removeNamed: (name) => `حذف نشانک ${iso(name)}`,
    full: "حداکثر 9 نشانک",
  },
  // DeviceTabs.tsx
  deviceTabs: {
    add: "افزودن دستگاه",
    offline: "آفلاین",
    offlineNamed: (name) => `${iso(name)} · آفلاین`,
  },
  // common.tsx
  common: {
    folder: "پوشه",
    pickButton: "انتخاب",
    pickAny: "پوشهٔ بازی، تصویر یا آرشیو",
    source: "منبع",
    accepted: "منابع پذیرفته‌شده",
    unknownTitle: "عنوان ناشناخته",
    unsigned: (n) =>
      plural(n, {
        zero: `${num(n)} فایل اجرایی امضا نشده است، بنابراین بازی راه‌اندازی نمی‌شود. تبدیل بازی آن را امضا می‌کند.`,
        one: "یک فایل اجرایی امضا نشده است، بنابراین بازی راه‌اندازی نمی‌شود. تبدیل بازی آن را امضا می‌کند.",
        other: `${num(n)} فایل اجرایی امضا نشده‌اند، بنابراین بازی راه‌اندازی نمی‌شود. تبدیل بازی آن‌ها را امضا می‌کند.`,
      }),
    patch: "پچ",
    ps4: "PS4",
    additionalContent: "محتوای اضافی",
    reading: "در حال خواندن منبع",
    unreadable: "منبع غیرقابل خواندن",
    backport: "بک‌پورت",
    emulators: "شبیه‌سازها",
    declares: (fw) => `اعلام‌شده: ${iso(fw)}`,
    fwUnknown: `فرم‌ور از فایل‌های اجرایی مشخص نیست (${iso("SDK")} قابل خواندن نیست)`,
    emulatorList: (names) => `شبیه‌سازها: ${iso(names)}`,
    otherEmulator: "دیگر",
    sdk: (v) => `${iso(`SDK ${v}`)} (اعلام‌شده)`,
    titleId: "شناسهٔ عنوان",
    version: "نسخه",
    firmware: "فرم‌ور",
    fwDeclared: "اعلام‌شده",
    fwBackport: "بک‌پورت",
    fwExecutables: "فایل‌های اجرایی",
    size: "اندازه",
    files: (n) => count(n, "فایل"),
    contentId: "شناسهٔ محتوا",
    entitlementKey: "کلید مجوز",
    noAmpr: `${iso("eboot.bin")} ${iso("libSceAmpr")} را وارد نمی‌کند`,
    traceRuntime: `محیط اجرایی ردیابی قدیمی ${iso("LZ4")}`,
    noRuntime: "محیط اجرایی وجود ندارد",
    packed: (kind) => `بسته‌بندی‌شده (${iso(kind)})`,
    zstdKept: `بسته‌های دارایی ${iso("ZSTD")}: تبدیل آن‌ها را نگه می‌دارد`,
    damaged: "بسته‌های خراب",
    unpacked: "بدون بسته‌بندی",
    packedDetail: (files, volumes, percent) =>
      `${count(files, "فایل")} در ${count(volumes, "حجم")}${percent === null ? "" : `، ${num(percent)}% اندازه`}`,
    index: {
      stale: `${iso("ampr_emu.index")} قدیمی است: تبدیل آن را تازه می‌کند`,
      damaged: `${iso("ampr_emu.index")} خراب است: تبدیل آن را بازنویسی می‌کند`,
      missing: `${iso("ampr_emu.index")} وجود ندارد: تبدیل یکی می‌نویسد`,
    },
    runtimeAction: (a) =>
      a === "install"
        ? `تبدیل ${iso("ampr-emu-ng")} همراه را نصب می‌کند`
        : a === "replace"
          ? `تبدیل محیط اجرایی را با ${iso("ampr-emu-ng")} همراه جایگزین می‌کند`
          : a === "keep"
            ? "تبدیل آن را نگه می‌دارد (تنظیمات)"
            : `تبدیل آن را اگر بسته‌های ${iso("LZ4")} را بخواند نگه می‌دارد، وگرنه با ${iso("ampr-emu-ng")} جایگزین می‌کند`,
    backportLibs: (exclusive, n) =>
      `${exclusive ? `${iso("fakelib2/")}، به‌تنهایی سوار شده` : iso("fakelib/")}، ${count(n, "کتابخانهٔ بک‌پورت")}`,
    findings: "یافته‌های بررسی اولیه",
    dlcTitle: (n) => `${iso("DLC")} تعبیه‌شده (${num(n)})`,
    dlcLabel: `${iso("DLC")} تعبیه‌شده`,
    dlcAll: (note) => `همهٔ محتوای ${iso("DLC")}: ${rtlIso(note)}.`,
    dlcIn: (folder, size) => `در ${iso(folder + "/")}، ${iso(size)}`,
    dlcNoData: `با شبیه‌ساز ${iso("DLC")} (${iso("dlc_emu.ini")}) باز شده است: فقط مجوز، بدون دادهٔ اختصاصی`,
    dlcStatus: (status) => `با شبیه‌ساز ${iso("DLC")} (${iso("dlc_emu.ini")}) باز شده است، وضعیت ${status ? iso(status) : "تعیین نشده"}`,
    dlcMerged: "ادغام‌شده در پوشه‌های بازی",
    backportFiles: "فایل‌های بک‌پورت",
    emulatorsIn: `شبیه‌سازها در ${iso("fakelib")}`,
    qr: (url) => `کد ${iso("QR")}: ${iso(url)}`,
    needsPassword: "این آرشیو به رمز عبور نیاز دارد.",
    enterPassword: "رمز عبور را وارد کنید",
    inArchive: (ext, size) => `در آرشیو ${iso(ext)} · ${iso(size)}`,
    archive: "آرشیو",
    parts: (n) => count(n, "بخش"),
    archiveRoot: (root) => `بازی در ${iso(root)}`,
    archiveAtRoot: "بازی در ریشهٔ آرشیو",
    solid: "یکپارچه",
    encrypted: "محافظت‌شده با رمز عبور",
  },
  // delete.tsx
  delete: {
    title: (folder) => (folder ? "این پوشه حذف شود؟" : "این تصویر حذف شود؟"),
    text: (folder) =>
      folder
        ? "پوشه و همهٔ محتویات آن برای همیشه حذف می‌شوند: نه سطل زباله و نه بازگردانی. اگر حذف در میانه متوقف شود، ممکن است بعضی از آن‌ها قبلاً حذف شده باشند."
        : "فایل تصویر برای همیشه حذف می‌شود: نه سطل زباله و نه بازگردانی.",
    no: "خیر",
    yes: "بله، حذف کن",
    archiveTitle: "این آرشیو حذف شود؟",
    archiveText: "فایل آرشیو برای همیشه حذف می‌شود: نه سطل زباله و نه بازگردانی. بخش‌های دیگر آرشیو چندبخشی دست‌نخورده می‌مانند.",
    fileTitle: "این فایل حذف شود؟",
    fileText: "فایل برای همیشه حذف می‌شود: نه سطل زباله و نه بازگردانی.",
  },
  // replace.tsx
  replace: {
    title: (n) =>
      plural(n, {
        zero: `${num(n)} مورد آنجا از قبل وجود دارد`,
        one: "یک مورد آنجا از قبل وجود دارد",
        other: `${num(n)} مورد آنجا از قبل وجود دارند`,
      }),
    inFolder: (folder) => <>در {node(folder)}:</>,
    more: (n) => `و ${count(n, "مورد دیگر")}`,
    text: "جایگزینی، موارد جدید را جایگزین آن‌ها می‌کند: فایل‌های قدیمی برای همیشه از بین می‌روند، نه سطل زباله و نه بازگردانی. پوشه‌ای با همان نام روی پوشهٔ دیگر ادغام می‌شود: فایل‌های هم‌نام جایگزین می‌شوند و همه‌چیز دیگر آنجا باقی می‌ماند.",
    cancel: "لغو",
    replace: "جایگزینی",
  },
  // password.tsx
  password: {
    title: "این آرشیو به رمز عبور نیاز دارد",
    text: "برای باز کردن آن، رمز عبور را وارد کنید.",
    wrong: "رمز عبور نادرست است. آن را بررسی کنید و دوباره تلاش کنید.",
    label: "رمز عبور",
    cancel: "لغو",
    unlock: "باز کردن قفل",
    checking: "در حال بررسی",
  },
  // main-http.tsx
  launch: {
    failure: {
      loader: `دسترسی به بارگذار ${iso("payload")} روی درگاه ${iso("9021")} ممکن نیست. ابتدا بارگذار خودکار (جیلبریک) را اجرا کنید، سپس ${iso("Dump Forge")} را دوباره باز کنید.`,
      missing: `نسخهٔ ذخیره‌شده‌ای از ${iso("Dump Forge")} یافت نشد (در ${iso("/data/dumpforge/")} یا روی درایو ${iso("USB")}). آن را یک‌بار از یک رایانه بارگذاری کنید؛ برای این آیکون نسخه‌ای نگه می‌دارد.`,
      timeout: `${iso("Dump Forge")} شروع شد اما پس از 30 ثانیه پاسخ نداد. ممکن است هنوز در حال شروع باشد (کنسول هنگام بیدار شدن از حالت خواب کند است).`,
      stopping: `${iso("Dump Forge")} قبلی هنوز در حال توقف است (لغو کارها و پاک‌سازی). کمی صبر کنید و دوباره تلاش کنید.`,
    },
    loadFailed: (e) => `بارگذاری صفحه ممکن نشد: ${iso(e)}`,
    noAnswer: `${iso("Dump Forge")} پاسخ نداد`,
    cantStart: `شروع ${iso("Dump Forge")} ممکن نیست`,
    retry: "تلاش مجدد",
    starting: `در حال شروع ${iso("Dump Forge")}…`,
    client: {
      unreachable: `دسترسی به ${iso("Dump Forge")} ممکن نیست. بررسی کنید ${iso("payload")} هنوز در حال اجرا باشد و این دستگاه روی همان شبکه باشد.`,
      noPlatform: `نمی‌توان تعیین کرد ${iso("Dump Forge")} روی ${iso("PS5")} در حال اجراست یا نه. برای تلاش مجدد تازه‌سازی کنید.`,
      quitUnreachable: `برای توقف ${iso("Dump Forge")}، دسترسی به آن ممکن نیست.`,
      stillAnswering: `${iso("Dump Forge")} پس از 2 دقیقه هنوز پاسخ می‌دهد؛ ${iso("PS5")} را بررسی کنید.`,
      gone: `دیگر توسط ${iso("Dump Forge")} گزارش نمی‌شود (قبل از دیدن نتیجه از تاریخچهٔ کارهایش حذف شده)`,
      uploadIncomplete: "بارگذاری کامل نشد.",
    },
  },
  // target.tsx
  target: {
    ps4Kraken: {
      fast: { label: "سریع", note: { text: `سطح ${num(1)} ${iso("zlib")}: سریع‌ترین ساخت. پیش‌فرض روی ${iso("PS5")}.` } },
      balanced: { label: "متعادل", note: { text: `سطح ${num(6)} ${iso("zlib")}.` } },
      smallest: { label: "کوچک‌ترین", note: { text: `سطح ${num(9)} ${iso("zlib")}: کوچک‌ترین بسته. پیش‌فرض روی رایانه.` } },
      stored: { label: "بدون فشرده‌سازی", note: { text: `بدون فشرده‌سازی، همان‌طور که ${iso("LibOrbisPkg")} می‌نویسد. برای بسته‌ای که نصب می‌شود اما راه‌اندازی نمی‌شود.` } },
    },
    kraken: {
      fast: { label: "سریع", note: { text: `سریع‌ترین ساخت. پیش‌فرض روی ${iso("PS5")}.` } },
      balanced: { label: "متعادل", note: { text: "حدود 2.6% کوچک‌تر، حدود 6 برابر کندتر." } },
      smallest: { label: "کوچک‌ترین", note: { text: `حدود 2.7% کوچک‌تر، حدود 9 برابر کندتر. نزدیک‌ترین به سطح ${iso("7")} ${iso("Sony")}. پیش‌فرض روی رایانه.` } },
      stored: { label: "بدون فشرده‌سازی", note: { text: "بدون فشرده‌سازی. برای بسته‌ای که نصب می‌شود اما راه‌اندازی نمی‌شود." } },
    },
    zlibHint: (n) =>
      n === 0 ? `سطح ${num(n)}: هر بلوک خام ذخیره می‌شود.` : n === 6 ? `سطح ${num(n)}: پیش‌فرض.` : n < 6 ? `سطح ${num(n)}: سریع‌تر، کمی بزرگ‌تر.` : `سطح ${num(n)}: کوچک‌تر، کندتر.`,
    imageInside: "تصویر داخلی",
    imageInsideLabel: `تصویر داخل ${iso("ffpfsc")}`,
    compressionLevel: "سطح فشرده‌سازی",
    compression: "فشرده‌سازی",
    fullVerify: "صحت‌سنجی کامل",
    fullVerifyHint: "برای بررسی خروجی، هر بایت را دوباره می‌خواند. زمان بیشتری می‌برد.",
    deleteSource: "حذف منبع",
    deleteSourceHint: "بدون بازگردانی. منبع فقط پس از تبدیل موفق حذف می‌شود.",
    deleteSourceNas: `نمی‌توان بازی روی ${iso("NAS")} را از اینجا حذف کرد.`,
    deleteSourceStrip: `هنگامی که شبیه‌ساز ${iso("DLC")} از ساخت کنار گذاشته شده باشد غیرفعال است: منبع تنها نسخهٔ داده‌های ${iso("DLC")} را دارد.`,
    separator: "نام نمی‌تواند جداکنندهٔ پوشه داشته باشد؛ برای پوشه از «تغییر» استفاده کنید.",
    badName: "نام نمی‌تواند خالی باشد، با نقطه شروع شود، با نقطه یا فاصله تمام شود یا کاراکترهای کنترلی داشته باشد.",
    tooLong: (bytes, max, folder) =>
      folder
        ? `بسیار طولانی: ${count(bytes, "بایت")}، حداکثر ${num(max)} (${iso("UTF-8")}).`
        : `بسیار طولانی: ${count(bytes, "بایت")} قبل از پسوند، حداکثر ${num(max)} (${iso("UTF-8")}).`,
    pkgExt: (ext) => `با ${iso(`.${ext}`)} تمام می‌شود، اما ${iso("FPKG")} با ${iso(".pkg")} ذخیره می‌شود: پسوند درایور را انتخاب می‌کند.`,
    otherExt: (ext, target) => `با ${iso(`.${ext}`)} تمام می‌شود، اما مقصد ${iso(target)} است: پسوند درایور را انتخاب می‌کند.`,
    extractInto: "استخراج در این پوشه",
    saveInto: "ذخیره در این پوشه",
    output: "خروجی",
    change: "تغییر",
    naming: "در حال تعیین نام…",
    chooseSourceFirst: "ابتدا یک منبع انتخاب کنید",
    fileName: "نام فایل",
    savedAs: (name, dir) => `با نام ${iso(name)} در ${iso(dir)} ذخیره شد`,
    inDir: (dir) => `در ${iso(dir)}`,
    generate: "ساخت نام بر اساس محتوا",
  },
  // Settings.tsx (Output names) and target.tsx's name pattern: generated output names
  naming: {
    title: "نام‌های خروجی",
    template: "الگوی نام",
    parts: { title: "عنوان", title_id: "شناسهٔ عنوان", version: "نسخه", pack: "نوع بسته‌بندی", region: "منطقه", fw: "فرم‌ور" },
    partsLabel: "درج یک بخش",
    insert: (part) => `درج ${rtlIso(part)}`,
    inUse: (part) => `${rtlIso(part)} از قبل در الگو است`,
    example: "مثال",
    length: "طول",
    bytes: (n, max) => `${num(n)} از ${num(max)} بایت.`,
    room: (n) =>
      plural(n, {
        zero: `${num(n)} بایت برای عنوان باقی مانده است.`,
        one: "یک بایت برای عنوان باقی مانده است.",
        other: `${num(n)} بایت برای عنوان باقی مانده‌اند.`,
      }),
    noRoom: "جایی برای عنوان باقی نمانده است: عنوان از نام کنار گذاشته می‌شود.",
    versionOut: "نسخه برای جا باز کردن از نام کنار گذاشته می‌شود.",
    cut: "نام در 63 بایت بریده می‌شود.",
    idOnly: "متن خود الگو 63 بایت را پر می‌کند، بنابراین خروجی با شناسهٔ عنوان نام‌گذاری می‌شود.",
    errors: {
      long: (max) => `الگو حداکثر ${num(max)} بایت است.`,
      open: `نشانهٔ ${iso("{")} بدون ${iso("}")} پایانی است.`,
      close: `نشانهٔ ${iso("}")} بدون ${iso("{")} آغازین است.`,
      unknown: (token) => `${iso(`{${token}}`)} یک بخش نیست: عنوان، شناسهٔ عنوان، نسخه، نوع بسته‌بندی، منطقه یا فرم‌ور را استفاده کنید.`,
      twice: (token) => `${iso(`{${token}}`)} دو بار در الگو است: هر بخش را فقط یک‌بار استفاده کنید.`,
      char: (c) => `نام نمی‌تواند ${iso(c)} داشته باشد.`,
      control: "نام نمی‌تواند کاراکتر کنترلی داشته باشد.",
      needsName: "نام به عنوان یا شناسهٔ عنوان نیاز دارد.",
    },
    notSaved: "ذخیره نشد: نام‌ها آخرین الگوی معتبر را نگه می‌دارند.",
    reset: "بازنشانی",
  },
  // UpdateToast.tsx: a newer release (checked at every start)
  update: {
    available: (v) => `${iso(`v${v}`)} در دسترس است`,
    update: "به‌روزرسانی",
    later: "بعداً",
    updating: "در حال به‌روزرسانی…",
    updatingNote: "نسخهٔ جدید در حال دانلود است. این صفحه خودش به آن به‌روزرسانی می‌شود.",
    installingNote: `نسخهٔ جدید در حال دانلود و نصب است. ${iso("PS5 Dump Forge")} خودش راه‌اندازی مجدد می‌شود.`,
    installingStage: `در حال نصب به‌روزرسانی… ${iso("PS5 Dump Forge")} خودش راه‌اندازی مجدد می‌شود.`,
    downloading: `دانلود در مرورگر شما باز می‌شود: این نسخه را با فایل دانلودشده جایگزین کنید (در ${iso("Mac")}، برنامه را از ${iso(".dmg")} به ${iso("Applications")} بکشید).`,
    downloadingCli: `دانلود در مرورگر باز می‌شود: ${iso("CLI")} ${iso("ps5-dump-forge")} را با فایل دانلودشده جایگزین کنید، یا ${iso("ps5-dump-forge update --install")} را روی رایانه‌ای که آن را اجرا می‌کند اجرا کنید.`,
    failed: (v) => `به‌روزرسانی به ${iso(`v${v}`)} ممکن نشد`,
    timeout: (v) => `${iso(`v${v}`)} طی یک دقیقه شروع نشد. اگر دانلود شده بود، ${iso("Dump Forge")} را متوقف کنید و برای تکمیل به‌روزرسانی دوباره باز کنید.`,
    retry: "تلاش مجدد",
    close: "بستن",
  },
  // Connect.tsx, ConnectHelp.tsx: pairing, Autodiscovery, saved devices
  connect: {
    thisDevice: "این دستگاه",
    howItWorks: "اتصال چگونه کار می‌کند",
    ipAddress: `نشانی ${iso("IP")}`,
    seen: (n, unit) =>
      unit === "m"
        ? plural(n, { one: "دیده‌شده: یک دقیقه پیش", other: `دیده‌شده: ${num(n)} دقیقه پیش` })
        : unit === "h"
          ? plural(n, { one: "دیده‌شده: یک ساعت پیش", other: `دیده‌شده: ${num(n)} ساعت پیش` })
          : unit === "d"
            ? plural(n, { one: "دیده‌شده: یک روز پیش", other: `دیده‌شده: ${num(n)} روز پیش` })
            : "دیده‌شده: همین حالا",
    listenError: (e) => `دستگاه‌های دیگر نمی‌توانند به این یکی دسترسی داشته باشند: ${iso(e)}`,
    unavailable: (e) => `«اتصال» در دسترس نیست: ${iso(e)}`,
    loading: "در حال بارگذاری",
    discover: "کشف خودکار",
    stop: "توقف",
    fileTransfer: "انتقال فایل",
    devices: "دستگاه‌ها",
    show: "نمایش",
    all: "همه",
    onlineOf: (n, total) => `${num(n)} از ${num(total)} آنلاین`,
    sendFilesTo: (name) => `ارسال فایل به ${iso(name)}`,
    userIs: (user) => `کاربر ${iso(user)}`,
    nearby: "دستگاه‌های اطراف",
    nearbyNone: "دستگاه جدیدی یافت نشد",
    addDevice: "افزودن دستگاه",
    addressExample: `${iso("192.168.1.20")} یا ${iso("nas.local")}`,
    addByProtocol: "یا افزودن بر اساس پروتکل:",
    savedEmpty: "هنوز دستگاه ذخیره‌شده‌ای نیست",
    savedEmptyHint: `کشف خودکار ${iso("Forge")} و فضای ذخیره‌سازی شبکه را در این شبکه پیدا می‌کند. یک دستگاه را جفت کنید و در آنجا اجازه دهید، یا یک ${iso("NAS")} ذخیره کنید.`,
    online: "آنلاین",
    offline: "آفلاین",
    computer: "رایانه",
    address: "نشانی",
    keyId: "شناسهٔ کلید",
    lastSeen: "آخرین مشاهده",
    status: "وضعیت",
    never: "هرگز",
    unknown: "ناشناخته",
    forget: "فراموشی",
    forgetNote: "فراموشی، جفت‌سازی را فقط از این دستگاه حذف می‌کند. برای استفادهٔ دوباره، آن را دوباره جفت کنید.",
    close: "بستن",
    cancel: "لغو",
    pairTitle: "جفت‌سازی دستگاه",
    pair: "جفت‌سازی",
    connectTo: "اتصال",
    probing: (address) => `در حال بررسی ${iso(address)}`,
    pairing: "در حال جفت‌سازی",
    waitingFor: (address) => `در انتظار اجازهٔ ${iso(address)} برای جفت‌سازی`,
    checkNumber: "شمارهٔ بررسی",
    checkHint: "باید با شماره‌ای که دستگاه دیگر نشان می‌دهد مطابقت داشته باشد.",
    denied: "دستگاه دیگر جفت‌سازی را رد کرد.",
    timedOut: "دستگاه دیگر به‌موقع اجازهٔ جفت‌سازی نداد.",
    pairBusy: "دستگاه دیگر درخواست‌های جفت‌سازی دیگری در انتظار دارد. یک دقیقه بعد دوباره تلاش کنید.",
    alreadyPaired: "این دستگاه قبلاً این یکی را ذخیره کرده است. ابتدا آنجا آن را فراموش کنید، سپس دوباره جفت کنید.",
    tooManyAttempts: "درخواست‌های ردشدهٔ زیادی. 10 دقیقه بعد دوباره تلاش کنید.",
    pairPromptTitle: (name) => `جفت‌سازی با ${iso(name)}؟`,
    pairPromptBody: (name, platform, ip) =>
      `${iso(name)} (${iso(platform)}، ${iso(ip)}) می‌خواهد با این دستگاه جفت شود. دستگاه جفت‌شده می‌تواند فایل‌های این دستگاه را بخواند و فایل‌های جدید اضافه کند.`,
    pairPromptCheck: (name) => `فقط اجازه دهید اگر ${iso(name)} همان شمارهٔ بررسی را نشان می‌دهد.`,
    allow: "اجازه",
    deny: "رد کردن",
    notPaired: "دستگاه دیگر این یکی را دیگر نمی‌شناسد. دوباره جفت کنید.",
    searching: "در حال جست‌وجو در این شبکه",
    forge: "Forge",
    save: "ذخیره",
    kindNas: "NAS",
    nasAddTitle: (protocol) => `افزودن ${iso("NAS")} از طریق ${iso(protocol)}`,
    nasEditTitle: (protocol) => `ویرایش ${iso("NAS")} از طریق ${iso(protocol)}`,
    nasName: "نام",
    nasAddressHint: `نشانی ${iso("IP")} یا نام میزبان؛ اگر ${iso("445")} نیست، ${iso(":port")} اضافه کنید`,
    nasUser: "نام کاربری",
    nasUserHint: "برای ورود به‌عنوان مهمان خالی بگذارید",
    ftpAddressHint: `نشانی ${iso("IP")} یا نام میزبان؛ اگر ${iso("21")} نیست، ${iso(":port")} اضافه کنید`,
    nfsAddressHint: `نشانی ${iso("IP")} یا نام میزبان؛ اگر ${iso("2049")} نیست، ${iso(":port")} اضافه کنید`,
    ftpUserHint: "برای ورود ناشناس خالی بگذارید",
    ftpNote: `${iso("FTP")} رمزگذاری نمی‌شود، شامل اطلاعات ورود.`,
    nfsNote: `${iso("NFS")} ورود ندارد: ${iso("Forge")} با دسترسی ${iso("root")} (${iso("NFSv4.1")}، وگرنه ${iso("NFSv3")}) متصل می‌شود، بنابراین ${iso("export")} سرور باید به این دستگاه اجازه دهد. ${iso("NFS")} رمزگذاری نمی‌شود.`,
    nasPassword: "رمز عبور",
    nasPasswordKeep: "برای نگه داشتن رمز عبور ذخیره‌شده خالی بگذارید",
    guest: "مهمان",
    passwordSaved: "ذخیره‌شده",
    passwordNone: "هیچ",
    edit: "ویرایش",
    nasForgetNote: `فراموشی، این ${iso("NAS")} و رمز عبور ذخیره‌شده‌اش را از این دستگاه حذف می‌کند.`,
    thisBrowser: "این مرورگر",
    uploadPick: "انتخاب فایل‌ها برای بارگذاری",
    uploading: (name, i, n) => `در حال بارگذاری ${iso(name)} (${num(i)} از ${num(n)})`,
    uploaded: "بارگذاری انجام شد",
    uploadSkipped: (names) => `بارگذاری نشد، چون پوشه یا پیوندی با آن نام آنجا هست: ${iso(names)}.`,
    uploadedBefore: (done, n) =>
      plural(done, {
        one: `${num(done)} از ${num(n)} فایل بارگذاری شد و روی این دستگاه باقی می‌ماند.`,
        other: `${num(done)} از ${num(n)} فایل بارگذاری شدند و روی این دستگاه باقی می‌مانند.`,
      }),
    cantUpload: "بارگذاری ممکن نیست:",
    send: "ارسال",
    downloadHere: "دانلود از این دستگاه",
    wholeRoot: "نمی‌توان کل دستگاه، اشتراک یا درایو را ارسال کرد: یک پوشهٔ داخل آن را انتخاب کنید.",
    helpPhone: `برای باز کردن این صفحه روی تلفن، کد ${iso("QR")} را اسکن کنید. آنجا، «انتقال» فایل‌های تلفن را به این دستگاه بارگذاری و فایل‌های این دستگاه را به تلفن دانلود می‌کند.`,
    help: [
      `«اتصال» نسخه‌های ${iso("Dump Forge")} روی ${iso("PS5")} و رایانه‌های شما در همان شبکه را به هم مرتبط می‌کند.`,
      "برای جفت‌سازی، کشف خودکار را اجرا کنید و زیر «دستگاه‌های اطراف» گزینهٔ «جفت‌سازی» را انتخاب کنید، یا نشانی‌ای را زیر «افزودن دستگاه» وارد کنید و سپس آن را روی دستگاه دیگر اجازه دهید. فقط زمانی اجازه دهید که هر دو صفحه شمارهٔ بررسی یکسان نشان دهند.",
      `${iso("NAS")} (${iso("SMB")}، ${iso("FTP")}، ${iso("NFS")}) به همین روش اضافه می‌شود. دستگاه‌های جفت‌شده و ${iso("NAS")} هم منبع بازی و هم مقصد خروجی‌اند؛ بازی‌هایشان آنجا ویرایش نمی‌شوند.`,
      "«انتقال»، در منوی کناری، فایل‌ها و پوشه‌ها را بین هر یک از آن‌ها کپی می‌کند. نامی که آنجا از قبل وجود دارد فقط پس از تأیید شما جایگزین می‌شود.",
    ],
    helpSecurity: `هیچ‌چیز بین دستگاه‌ها رمزگذاری نمی‌شود: هر کسی روی شبکهٔ شما می‌تواند آن را بخواند. رمز عبور ${iso("NAS")} ذخیره‌شده روی این دستگاه بدون رمزگذاری نگه داشته می‌شود. فقط روی شبکهٔ خانگی خود از «اتصال» استفاده کنید.`,
    helpSpeed: `آزمون سرعت، در ردیف یک دستگاه جفت‌شده یا جزئیاتش، ${iso("128 MiB")} به آن می‌فرستد و ${iso("128 MiB")} برمی‌گرداند، چیزی روی دیسک نمی‌نویسد و سرعت شبکه را در هر جهت نشان می‌دهد.`,
    speedTest: "آزمون سرعت",
    speedTestWith: (name) => `آزمون سرعت با ${iso(name)}`,
    speedTesting: "در حال آزمون",
    speedResult: (up, down) => `بارگذاری ${iso(`${up} MB/s`)} · دانلود ${iso(`${down} MB/s`)}`,
    speedFailed: "آزمون سرعت ناموفق بود:",
    speedNote: `${iso("128 MiB")} می‌فرستد و ${iso("128 MiB")} برمی‌گرداند؛ چیزی روی دیسک نوشته نمی‌شود.`,
    installTitle: `${iso("Dump Forge")} روی ${iso("PS5")}`,
    ps5Address: `نشانی ${iso("PS5")}`,
    install: `نصب روی ${iso("PS5")}`,
    installHint: `به بارگذار ${iso("ELF")} کنسول نیاز دارد که روی شبکه گوش دهد (درگاه ${iso("9021")}).`,
    findingRelease: `در حال یافتن نسخه روی ${iso("GitHub")}`,
    installing: (v, host) => `در حال نصب ${iso("Dump Forge")} ${iso(v)} روی ${iso(host)}`,
    installed: (v, host) => `${iso("Dump Forge")} ${iso(v)} روی ${iso(host)} شروع می‌شود. پس از اجرا، از «افزودن دستگاه» آن را جفت کنید.`,
    noRelease: `نسخهٔ ${iso("PS5")} ${iso("Dump Forge")} در ${iso("GitHub")} یافت نشد. اتصال اینترنت این رایانه را بررسی کنید و دوباره تلاش کنید.`,
    otherPayload: `هر ${iso("payload")} ${iso("ELF")} دیگری:`,
    sendPayload: `ارسال ${iso("payload")}`,
    pickPayload: `انتخاب ${iso("payload")} ${iso("ELF")}`,
    sendingPayload: (name, host) => `در حال ارسال ${iso(name)} به ${iso(host)}`,
    sentPayload: (name, size, host) => `${iso(name)} (${iso(size)}) به ${iso(host)} ارسال شد.`,
    helpInstallTitle: `نصب ${iso("Dump Forge")} روی ${iso("PS5")} با یک کلیک`,
    helpInstallText: `از کارت نصب ${iso("Dump Forge")} برای ارسال ${iso("payload")} به کنسول استفاده کنید. نسخهٔ متناسب (یا جدیدترین) را از ${iso("GitHub")} دانلود و اجرا می‌کند.`,
  },
  // Install.tsx, InstallDialog.tsx, Files.tsx and Connect.tsx's Install pkg
  install: {
    cantInstall: "نصب ممکن نیست:",
    content: { game: "بازی", patch: "پچ", additional_content: "محتوای اضافی", unknown: "ناشناخته" },
    install: "نصب",
    installName: (name) => `نصب ${iso(name)}`,
    tag: "نصب",
    title: "این بسته نصب شود؟",
    titleOn: (device) => `این بسته روی ${iso(device)} نصب شود؟`,
    file: "فایل",
    game: "بازی",
    titleId: "شناسهٔ عنوان",
    version: "نسخه",
    size: "اندازه",
    text: `${iso("PS5")} بسته را از ${iso("Dump Forge")} دریافت و نصب می‌کند. تا پایان کار، ${iso("Dump Forge")} را در حال اجرا نگه دارید.`,
    reinstall: `اگر این بازی از قبل نصب شده باشد، ${iso("PS5")} نسخهٔ نصب‌شده را پیش از نصب این یکی حذف می‌کند.`,
    cancel: "لغو",
    confirm: "نصب",
    installPkg: `نصب ${iso("pkg")}`,
    installPkgOn: (device) => `نصب بسته روی ${iso(device)}`,
    pickTitle: "انتخاب بسته‌ها برای نصب",
    showList: (n) => `نمایش ${count(n, "بسته")}`,
    titleMany: (n, device) => device ? `نصب ${count(n, "بسته")} روی ${iso(device)}؟` : `نصب ${count(n, "بسته")}؟`,
    total: "اندازهٔ کل",
    screen: "نصب",
    add: "افزودن بسته‌ها",
    clear: "پاک کردن",
    queued: "بسته‌های آمادهٔ نصب",
    emptyHint: "روی «نصب» یک بسته در «ذخیره‌سازی» یا «انتقال» بزنید، یا اینجا بسته اضافه کنید.",
    remove: (name) => `حذف ${iso(name)} از فهرست`,
    installN: (n) => `نصب ${count(n, "بسته")}`,
    installOn: "نصب روی",
    noPs5: `هیچ ${iso("PS5")} جفت‌شده‌ای آنلاین نیست. «اتصال» را باز کنید تا جفت یا بیدار کنید.`,
    openConnect: "باز کردن «اتصال»",
    needPackages: "ابتدا یک بسته اضافه کنید.",
    offline: (device) => `${iso(device)} آفلاین است. آن را بیدار کنید یا ${iso("PS5")} دیگری انتخاب کنید.`,
    startedMany: (n, device) =>
      device
        ? `${iso(device)} در حال نصب ${count(n, "بسته")} است. کارها در «صف» فهرست شده‌اند.`
        : `در حال نصب ${count(n, "بسته")}. کارها در «صف» فهرست شده‌اند.`,
    failedSome: (n) =>
      plural(n, {
        zero: `${num(n)} بسته شروع نشد:`,
        one: "یک بسته شروع نشد:",
        other: `${num(n)} بسته شروع نشدند:`,
      }),
  },
  // Build's Restore metadata online switch (build/options.tsx); the Queue's tag
  metadata: {
    tag: "فراداده",
    cant: "بازیابی فراداده ممکن نیست:",
    label: "بازیابی آنلاین فراداده",
    buildHint: `قبل از ساخت، ${iso("param.json")}، تصاویر، صدا و جداول ${iso("PlayGo")} این نسخه را از سرور به‌روزرسانی ${iso("Sony")} دانلود و هرجا با فایل‌های منبع متفاوت باشند، در خروجی قرار می‌دهد. خود بازی تغییر نمی‌کند. به اینترنت نیاز دارد؛ بدون آن ساخت همان‌طور ادامه می‌یابد.`,
    buildSummary: `فرادادهٔ ${iso("Sony")} را در خروجی قرار می‌دهد (خود بازی تغییر نمی‌کند)`,
  },
  // workbench/: the hub, the tools' header, empty and closing cards
  workbench: {
    title: "میز کار",
    pickText: "پوشهٔ بازی یا تصویر. همهٔ ابزارهای اینجا روی آن باز می‌شوند.",
    pickGame: "انتخاب بازی",
    pickFirst: "ابتدا یک بازی انتخاب کنید. این ابزارها روی آن باز می‌شوند.",
    noGame: "بازی‌ای نیست",
    noGamePicked: "بازی انتخاب نشده است",
    change: "تغییر",
    open: "باز کردن",
    more: "ابزارهای بیشتر",
    isNew: "جدید",
    needsPkg: `به ${iso(".pkg")} نیاز دارد`,
    summary: "خلاصه",
    groups: { check: "بررسی", change: "تغییر", package: "بسته‌بندی" },
    tools: {
      edit: {
        name: "ویرایش فایل‌ها",
        line: "افزودن، جایگزینی، تغییر نام، حذف و استخراج فایل‌ها. پوشه مستقیم تغییر می‌کند، تصویر در همان‌جا اگر فرمت اجازه دهد، یا به‌صورت نسخهٔ بازسازی‌شده.",
        empty: "بازی‌ای انتخاب کنید تا فایل‌هایش را اضافه، جایگزین، تغییر نام یا حذف کنید.",
      },
      check: {
        name: "بررسی بازی",
        line: "چیزی را که ممکن است از راه‌اندازی بازی جلوگیری کند پیدا می‌کند.",
        empty: "بازی‌ای انتخاب کنید تا بررسی شود چه چیزی ممکن است از راه‌اندازی آن جلوگیری کند.",
      },
      compare: {
        name: "مقایسه",
        line: "تفاوت با یک نسخهٔ دوم. برای آن بازی درخواست می‌کند.",
        empty: `ابتدا بازی ${iso("A")} را انتخاب کنید. سپس مقایسه برای نسخهٔ دوم، ${iso("B")}، درخواست می‌کند.`,
      },
      languages: {
        name: "زبان‌ها",
        line: "زبان‌هایی را که با آن‌ها بازی نمی‌کنید حذف می‌کند.",
        empty: "بازی‌ای انتخاب کنید تا زبان‌هایی را که با آن‌ها بازی نمی‌کنید حذف کنید.",
      },
      metadata: {
        name: "بازیابی فراداده",
        line: `فایل‌های اصلی ${iso("sce_sys")} از سرور ${iso("Sony")}. به اینترنت نیاز دارد.`,
        empty: `بازی‌ای انتخاب کنید تا فایل‌های ${iso("sce_sys")} آن را از سرور ${iso("Sony")} بازیابی کنید.`,
      },
      dlc: {
        name: `بسته‌های ${iso("DLC")}`,
        line: `${iso("FPKG")} جدا برای هر ${iso("DLC")} در ${iso("dlc_emu.ini")}. بازی همان‌طور باقی می‌ماند.`,
        empty: `بازی‌ای انتخاب کنید تا بسته‌های ${iso("DLC")} آن ساخته شوند.`,
      },
      patch: {
        name: "اعمال پچ",
        line: "بستهٔ پچ و بازی پایه، به‌صورت بازی به‌روزرسانی‌شده ساخته می‌شوند.",
        empty: `یک بستهٔ پچ (${iso(".pkg")}) انتخاب کنید تا روی بازی پایه‌اش اعمال شود.`,
      },
      makepatch: {
        name: "ساخت پچ",
        line: "بستهٔ به‌روزرسانی از بازی پایه و پوشهٔ فایل‌های تغییر‌یافته.",
        empty: `بستهٔ پایهٔ بازی (${iso(".pkg")}) را انتخاب کنید تا برای آن به‌روزرسانی بسازید.`,
      },
    },
    patchTag: "پچ",
    makePatchTag: "ساخت پچ",
    makePatchType: `بستهٔ به‌روزرسانی برای بازی پایه: آن را روی پایه از طریق ${iso("Debug Settings › Package Installer")} نصب کنید.`,
    checkTag: "بررسی بازی",
    compareTag: "مقایسه",
  },
  // workbench/Patch.tsx: the Apply patch tool
  wbPatch: {
    heading: "بازی پایه",
    lead: "بسته‌ای که این پچ از آن ساخته شده است: همان بازی، در نسخه‌ای پیش از به‌روزرسانی. پچ فقط شامل تغییرات است؛ بقیه از پایه خوانده می‌شود.",
    pick: `انتخاب فایل ${iso(".pkg")} پایه`,
    pickTitle: `فایل ${iso(".pkg")} بازی پایه`,
    ps4Lead: `به‌روزرسانی ${iso("PS4")} که در بازی‌اش ادغام شده است: بازی در نسخهٔ به‌روزرسانی، در هر فرمت.`,
    ps4PickTitle: `فایل ${iso(".pkg")} بازی ${iso("PS4")}`,
    notPs4Game: `آن بسته بازی ${iso("PS4")} نیست: بازی‌ای را انتخاب کنید که این به‌روزرسانی برای آن است.`,
    changeBase: "تغییر",
    pickFirst: "ابتدا بستهٔ پایه را انتخاب کنید",
    isPatch: `این بسته خود پچ است؛ پایه فایل ${iso(".pkg")} خود بازی است.`,
    otherGame: (base, patch) => `آن بسته ${iso(base)} است، نه ${iso(patch)}: پچ فقط روی بازی خودش اعمال می‌شود.`,
    noContentId: "آن بسته شناسهٔ محتوا ندارد.",
    onDevice: "پایه باید روی این دستگاه باشد.",
    baseLine: (title, id, version) => `${iso(title)} · ${iso(id)} · ${iso(version)}`,
    target: "فرمت",
    output: "خروجی",
    outputPending: "در حال تعیین نام خروجی…",
    pickOutput: "پوشه برای بستهٔ جدید",
    sumBuilds: (title, version) => `${iso(title)} ${iso(version)} را از پچ و بستهٔ پایه‌اش می‌سازد.`,
    space: (free, dir) =>
      free === null ? null : (
        <>
          {iso(free)} در <span className="path">{iso(dir)}</span> آزاد است. اندازهٔ خود پچ قبل از کار مشخص نیست.
        </>
      ),
    go: "اعمال پچ",
    running: "در حال اعمال پچ",
    failed: (why) => `پچ ناموفق بود: ${iso(why)}`,
  },
  // workbench/MakePatch.tsx: the Make patch tool
  wbMakePatch: {
    notPkg: `ساخت پچ به بستهٔ پایهٔ بازی نیاز دارد: ${iso(".pkg")} انتخاب کنید.`,
    isPatch: `این بسته خود پچ است؛ پایه فایل ${iso(".pkg")} خود بازی است.`,
    isDlc: "این بسته محتوای اضافی است، نه بازی.",
    isPs4: `بستهٔ ${iso("PS4")} نمی‌تواند پایه باشد: ساخت پچ برای بازی‌های ${iso("PS5")} است.`,
    onDevice: "پایه باید روی این دستگاه باشد.",
    heading: "تغییرات",
    lead: "پوشه‌ای با چیدمان مشابه بازی، که فقط شامل فایل‌های تغییر یا افزودنی است.",
    pick: "انتخاب پوشهٔ تغییرات",
    pickTitle: "پوشهٔ فایل‌های تغییر‌یافته",
    change: "تغییر",
    pickFirst: "ابتدا پوشهٔ تغییرات را انتخاب کنید",
    output: "خروجی",
    outputPending: "در حال تعیین نام خروجی…",
    pickOutput: "پوشه برای بستهٔ جدید",
    sumBase: (title, version) => `پایه: ${iso(title)} ${iso(version)}.`,
    sumVersion: (version) => `نسخه: یک مرحله بالاتر از ${iso(version)}، مگر اینکه ${iso("param.json")} خود پوشه نسخه‌ای تعیین کرده باشد.`,
    space: (free, dir) =>
      free === null ? null : (
        <>
          {iso(free)} در <span className="path">{iso(dir)}</span> آزاد است. اندازهٔ خود پچ قبل از کار مشخص نیست.
        </>
      ),
    go: "ساخت پچ",
    running: "در حال ساخت پچ",
    failed: (why) => `ساخت پچ ناموفق بود: ${iso(why)}`,
  },
  // workbench/Dlc.tsx: the DLC packages tool
  wbDlc: {
    heading: `در ${iso("dlc_emu.ini")} این بازی`,
    count: (n, of, size) => `${num(n)} از ${num(of)} انتخاب‌شده، ${iso(size)} محتوا`,
    lead: `${iso("FPKG")} جدا برای هر ${iso("DLC")} می‌سازد؛ بازی همان‌طور باقی می‌ماند. ${iso("dlc_emu.ini")} و پوشه‌های ${iso("DLC")} آن حذف نمی‌شوند.`,
    none: `هیچ محتوای ${iso("DLC")} در ${iso("dlc_emu.ini")} این بازی نیست. ${iso("DLC")} داخل بسته‌ها یافت نمی‌شود.`,
    content: (size) => `پوشهٔ محتوا، ${iso(size)}`,
    licence: "فقط مجوز",
    licenceNoData: "فقط مجوز، بدون داده",
    notBuildable: `${iso("[PSAC]")} یا ${iso("[PSAL]")} نیست: بسته‌ای نیست`,
    output: "پوشهٔ خروجی",
    sameFolder: "همان پوشهٔ بازی",
    pickTitle: `پوشه برای بسته‌های ${iso("DLC")}`,
    note: `یک ${iso("FPKG")} برای هر ${iso("DLC")}، با شناسهٔ محتوای آن؛ یکی که از قبل در این پوشه باشد نادیده گرفته می‌شود. «پوشهٔ محتوا» یا «فقط مجوز» از پوشهٔ هر ${iso("DLC")} کنار فایل ${iso("ini")} خوانده می‌شود، نه از بخش آن. ${iso("DLC")} داخل بسته‌ها یافت نمی‌شود.`,
    sumList: (n, names) => `${count(n, "بسته")}: ${iso(names)}`,
    sumNone: `هیچ محتوای ${iso("DLC")} انتخاب نشده است`,
    sumInto: (dir) => (
      <>
        یک {iso("FPKG")} برای هر {iso("DLC")}، با شناسهٔ محتوا، در <span className="path">{iso(dir)}</span>
      </>
    ),
    sumStays: "بازی همان‌طور باقی می‌ماند",
    space: (size, free, dir) =>
      free === null ? (
        `${iso(size)} محتوا برای بسته‌بندی.`
      ) : (
        <>
          {iso(size)} محتوا برای بسته‌بندی. {iso(free)} در <span className="path">{iso(dir)}</span> آزاد است.
        </>
      ),
    go: (n) => `ساخت ${count(n, "بسته")}`,
    goNone: "ساخت بسته‌ها",
    pickFirst: "ابتدا یک بازی انتخاب کنید.",
    chooseFirst: `ابتدا یک محتوای ${iso("DLC")} انتخاب کنید.`,
  },
  // workbench/Check.tsx
  wbCheck: {
    last: "آخرین بررسی",
    none: "هنوز بررسی نشده است. «اجرای بررسی» هر فایل را می‌خواند و چیزهایی را که ممکن است از راه‌اندازی بازی جلوگیری کنند فهرست می‌کند.",
    when: (time, files, size) => `${rtlIso(time)}، همهٔ فایل‌ها به‌طور کامل خوانده شدند، ${rtlIso(files)}، ${iso(size)}`,
    changedSince: "قدیمی: بازی از آن زمان تغییر کرده است",
    outOfDate: (n) => plural(n, { one: "قدیمی: یک ویرایش در انتظار", other: `قدیمی: ${num(n)} ویرایش در انتظار` }),
    problems: "مشکلات",
    warnings: "هشدارها",
    passed: "موفق",
    what: {
      missing: "فایل مورد نیاز بازی گم شده است",
      unreadable: "یک فایل به‌طور کامل قابل خواندن نیست",
      module_case: "نام یک ماژول از نظر حالت حروف متفاوت است",
      case_collision: "نام‌ها فقط از نظر حالت حروف متفاوت‌اند",
      unsigned: "یک فایل اجرایی امضا نشده",
      ampr_index: `${iso("ampr_emu.index")} با بازی مطابقت ندارد`,
      leftover: "یک فایل ناتمام باقی‌مانده",
      packs: "بسته‌های خراب",
    },
    pass: {
      missing: { what: `${iso("param.json")} و ${iso("eboot.bin")} وجود دارند`, why: "بازی برای خوانده شدن و راه‌اندازی به هر دو نیاز دارد." },
      unreadable: { what: "همهٔ فایل‌ها به‌طور کامل خوانده می‌شوند", why: "هیچ فایلی ناتمام نمانده یا خطای خواندن نداشته است." },
      module_case: { what: "نام ماژول‌ها با آنچه بازی بارگذاری می‌کند مطابقت دارد", why: `${iso("PS5")} حروف بزرگ و کوچک را متفاوت می‌داند.` },
      case_collision: { what: "هیچ نامی فقط از نظر حالت حروف با دیگری متفاوت نیست", why: `دو نامی که فقط از نظر حالت حروف متفاوت‌اند نمی‌توانند در یک پوشه روی ${iso("exfat")} باشند.` },
      unsigned: { what: "هیچ فایل اجرایی امضا نشده‌ای نیست", why: "هر فایل اجرایی همان‌طور راه‌اندازی می‌شود." },
      ampr_index: { what: `هیچ ${iso("ampr_emu.index")} قدیمی‌ای نیست`, why: "هیچ فهرست بسته‌ای با فایل‌های بازی اختلاف ندارد." },
      leftover: { what: "هیچ کار ناتمامی نیست", why: "هیچ فایل ناتمام یا سابقهٔ بازگردانی‌ای کنار بازی منتظر نیست." },
      packs: { what: "هیچ بستهٔ خرابی نیست", why: "فهرست و سرآیند حجم‌های بسته‌ها معتبر خوانده می‌شوند." },
    },
    addRename: "افزودن تغییر نام به «ویرایش»",
    renamePending: "تغییر نام در «ویرایش» در انتظار است",
    cantQueue: "«ویرایش فایل‌ها» اکنون نمی‌تواند تغییر نام را بپذیرد: هنوز بازی را می‌خواند یا تغییرات را اعمال می‌کند. وقتی تمام شد دوباره تلاش کنید.",
    compareCopy: "مقایسه با یک نسخه",
    fixedByConversion: "با هر تبدیل رفع می‌شود",
    truncated: "فقط اولین 1,000 یافته از هر نوع فهرست می‌شوند.",
    reads: "هر فایل بازی را به‌طور کامل می‌خواند",
    readsN: (files, size) => `هر فایل بازی را به‌طور کامل می‌خواند: ${rtlIso(files)}، ${iso(size)}`,
    pendingLine: (n) =>
      plural(n, {
        zero: `بازی را همان‌طور که روی دیسک است می‌خواند: ${num(n)} ویرایش در انتظار پس از «اعمال»`,
        one: "بازی را همان‌طور که روی دیسک است می‌خواند: یک ویرایش در انتظار پس از «اعمال»",
        other: `بازی را همان‌طور که روی دیسک است می‌خواند: ${num(n)} ویرایش در انتظار پس از «اعمال»`,
      }),
    nothing: "بررسی هیچ چیزی در بازی تغییر نمی‌دهد.",
    pickFirst: "ابتدا یک بازی انتخاب کنید.",
    run: "اجرای بررسی",
    running: "در حال بررسی",
    failed: (error) => `بررسی ناموفق بود: ${iso(error)}`,
  },
  // workbench/Compare.tsx
  wbCompare: {
    games: "بازی‌های مقایسه‌شده",
    a: "A",
    b: "B",
    path: (label, path) => `${iso(label)}: ${iso(path)}`,
    noB: `${iso("B")}: هنوز انتخاب نشده است`,
    pickBButton: `انتخاب ${iso("B")}`,
    how: "مقایسه چگونه کار می‌کند",
    fast: "سریع",
    full: "کامل",
    fastTitle: "نام‌ها و اندازه‌ها",
    fullTitle: `${iso("BLAKE3")} هر فایلی که اندازهٔ یکسان دارد`,
    fastLine: "سریع: نام‌ها و اندازه‌ها را مقایسه می‌کند، هیچ فایلی خوانده نمی‌شود",
    fullLine: `کامل: همچنین هر فایل با همان اندازه را در هر دو بازی می‌خواند و ${iso("BLAKE3")} آن را مقایسه می‌کند`,
    result: (other, full) => `با ${iso(other)} مقایسه شد، ${full ? "بر اساس محتوا" : "بر اساس اندازه"}.`,
    added: `افزوده‌شده در ${iso("B")}`,
    removed: `حذف‌شده در ${iso("B")}`,
    changed: "تغییر‌یافته",
    same: "یکسان",
    status: { added: "افزوده", removed: "حذف‌شده", changed: "تغییر‌یافته" },
    differences: "تفاوت‌ها",
    changedOnly: "فقط تغییر‌یافته",
    identical: `هیچ تفاوتی نیست: ${iso("B")} همان فایل‌های ${iso("A")} را دارد.`,
    filter: "صافی بر اساس مسیر",
    filterLabel: "صافی تفاوت‌ها بر اساس مسیر",
    shown: (shown, of) => `${iso(shown)} از ${iso(of)} نمایش داده می‌شود. اندازه، اندازهٔ فایل در ${iso("B")} است و تفاوت، ${iso("B")} منهای ${iso("A")}.`,
    truncated: (n) => `فقط اولین ${iso(n)} تفاوت فهرست شده‌اند؛ شمارش‌ها دقیق‌اند.`,
    nothing: "مقایسه در هیچ‌یک از دو بازی تغییر ایجاد نمی‌کند.",
    pickFirst: `ابتدا بازی ${iso("A")} و سپس ${iso("B")} را انتخاب کنید.`,
    pickB: `${iso("B")}، نسخه‌ای که باید با آن مقایسه شود، را انتخاب کنید.`,
    samePath: `${iso("B")} همان مسیر ${iso("A")} است.`,
    compare: "مقایسه",
    running: "در حال مقایسه",
    failed: (error) => `مقایسه ناموفق بود: ${iso(error)}`,
  },
  // workbench/Languages.tsx
  wbLanguages: {
    keep: "زبان‌های قابل نگه‌داشت",
    declared: (n) => plural(n, { one: "یک زبان با فایل‌های اختصاصی خود", other: `${num(n)} زبان با فایل‌های اختصاصی خود` }),
    loading: "در حال جست‌وجوی فایل‌های زبان…",
    failed: (error) => `خواندن زبان‌های بازی ممکن نیست: ${iso(error)}`,
    none: "هیچ زبانی جز زبان پیش‌فرض اینجا فایل اختصاصی ندارد، بنابراین چیزی برای حذف نیست.",
    defaultWhy: "زبان پیش‌فرض بازی، همیشه نگه داشته می‌شود.",
    loose: (size) => `${iso(size)} جدا`,
    keepTag: "نگه‌داشتن",
    removeTag: "حذف",
    deleteTag: "حذف",
    packedTag: "نگه‌داشته‌شده: داخل بسته‌ها",
    candidates: (n) => plural(n, { one: "یک فایل نامزد حذف", other: `${num(n)} فایل نامزد حذف` }),
    more: (n) => `و ${iso(n)} مورد دیگر`,
    truncated: "بازی فایل‌های زیادی دارد: فقط 200,000 مورد اول بررسی شدند.",
    cantQueue: "«ویرایش فایل‌ها» اکنون نمی‌تواند حذف‌ها را بپذیرد. «ویرایش فایل‌ها» را باز کنید، صبر کنید خواندن بازی تمام شود، سپس دوباره بفرستید.",
    removes: (n, names) =>
      plural(n, {
        zero: `${num(n)} زبان حذف می‌شود: ${iso(names)}`,
        one: `یک زبان حذف می‌شود: ${iso(names)}`,
        other: `${num(n)} زبان حذف می‌شوند: ${iso(names)}`,
      }),
    removesNone: "هیچ زبانی حذف نمی‌شود: همه نگه داشته می‌شوند",
    size: (files, size) => `${rtlIso(files)}، ${iso(size)}. فایل‌های داخل بسته‌ها یا مشترک بین زبان‌ها باقی می‌مانند`,
    experimental: "آزمایشی: تشخیص فایل‌های متعلق به هر زبان حدسی بر اساس نام آن‌هاست. قبل از اعمال، فهرست را در «ویرایش فایل‌ها» بررسی کنید",
    nothing: "اینجا چیزی حذف نمی‌شود: حذف‌ها به «ویرایش فایل‌ها» به‌عنوان تغییرات در انتظار یا به «ساخت» به‌عنوان فایل‌هایی که باید کنار گذاشته شوند ارسال می‌شوند.",
    useInBuild: "استفاده در «ساخت»",
    sendToEdit: "ارسال به «ویرایش فایل‌ها»",
    pickFirst: "ابتدا یک بازی انتخاب کنید.",
    untick: "علامت زبان‌هایی را که می‌خواهید حذف شوند بردارید.",
    noLoose: "فایل‌های این زبان‌ها فقط داخل بسته‌ها هستند: چیزی قابل حذف نیست.",
  },
  // workbench/Metadata.tsx
  wbMetadata: {
    title: `فایل‌های بازی و فایل‌های ${iso("Sony")}`,
    none: `ابتدا فایل‌های ${iso("Sony")} برای این نسخه دانلود و با فایل‌های بازی مقایسه می‌شوند. تا زمانی که بازیابی نکنید چیزی نوشته نمی‌شود.`,
    restored: "بازیابی شد. برای دیدن فایل‌ها به‌حالت کنونی، دوباره مقایسه کنید.",
    file: "فایل",
    inGame: "در بازی",
    onSony: `روی سرور ${iso("Sony")}`,
    state: "وضعیت",
    same: "یکسان",
    differs: "متفاوت",
    keepRuntime: "نگه داشتن نسخهٔ محیط اجرایی بازی",
    bytesNote: "«یکسان» و «متفاوت» بایت‌های فایل‌ها را مقایسه می‌کنند، نه اندازه‌هایشان را.",
    link: "پیوند یا فایل فراداده",
    linkPlaceholder: `خالی: پیوند خود بازی از ${iso("param.json")}`,
    pickTitle: `انتخاب فایل ${iso("XML")} نسخه، ${iso("manifest")} یا ${iso("_sc.pkg")}`,
    compares: `فایل‌های ${iso("sce_sys")} این نسخه را از ${iso("Sony")} دانلود و با فایل‌های بازی مقایسه می‌کند؛ چیزی نوشته نمی‌شود`,
    restores: (n, names) =>
      plural(n, {
        zero: `${num(n)} فایل بازیابی می‌شود: ${iso(names)}`,
        one: `یک فایل بازیابی می‌شود: ${iso(names)}`,
        other: `${num(n)} فایل بازیابی می‌شوند: ${iso(names)}`,
      }),
    noFile: "هیچ فایلی انتخاب نشده است",
    allSame: `فایل‌های بازی با فایل‌های ${iso("Sony")} مطابقت دارند: چیزی برای بازیابی نیست.`,
    downloads: (size) => `آن‌ها را دوباره (${iso(size)}) دانلود می‌کند، سپس به‌صورت یک ویرایش که در «صف» دیده می‌شود می‌نویسد`,
    keepsRuntime: "نگه داشتن نسخهٔ محیط اجرایی بازی",
    originalRuntime: "همچنین نسخهٔ اصلی محیط اجرایی بازیابی می‌شود",
    needsInternet: "به اینترنت نیاز دارد.",
    compare: `مقایسه با فایل‌های ${iso("Sony")}`,
    again: "مقایسهٔ دوباره",
    restore: (n) => plural(n, { one: "بازیابی یک فایل", other: `بازیابی ${num(n)} فایل` }),
    pickFirst: "ابتدا یک بازی انتخاب کنید.",
    running: "در حال کار",
    failed: (error) => `ناموفق: ${iso(error)}`,
    confirmTitle: (n) => plural(n, { one: "بازیابی یک فایل؟", other: `بازیابی ${num(n)} فایل؟` }),
    confirmFolder: "فایل‌ها مستقیماً در پوشهٔ بازی نوشته می‌شوند. امکان بازگردانی نیست.",
    confirmImage: "تصویر تغییر می‌کند. امکان بازگردانی نیست؛ اگر بازیابی ناموفق باشد، تصویر به حالت قبلی بازگردانده می‌شود.",
  },
  // App.tsx: the side rail
  rail: {
    build: "ساخت",
    settings: "تنظیمات",
    queue: "صف",
    transfer: "انتقال",
    install: "نصب",
    collapse: "جمع کردن منو",
    expand: "باز کردن منو",
  },
  // Queue.tsx
  queue: {
    empty: "هنوز کاری نیست. ساخت‌ها، ویرایش‌ها، انتقال‌ها و نصب‌ها اینجا نمایش داده می‌شوند.",
    counts: (running, queued, failed, done): string =>
      [
        running && `${num(running)} در حال اجرا`,
        queued && `${num(queued)} در صف`,
        failed && `${num(failed)} ناموفق`,
        done && `${num(done)} انجام‌شده`,
      ]
        .filter(Boolean)
        .join("، ") || "چیزی برای نمایش نیست",
    retryFailed: (n): string => (n > 0 ? `تلاش مجدد برای موارد ناموفق (${num(n)})` : "تلاش مجدد برای موارد ناموفق"),
    retrying: (i, n) => `تلاش مجدد ${num(i)} از ${num(n)}`,
    clearFinished: "پاک کردن انجام‌شده‌ها",
    hold: "نگه داشتن صف",
    start: "شروع صف",
    heldNote: "صف نگه داشته شده است: کارهای جدید تا شروع صف منتظر می‌مانند.",
    filters: { all: "همه", running: "فعال", failed: "ناموفق", done: "انجام‌شده" },
    filterLabel: "نمایش",
    noneShown: "هیچ کاری با این صافی مطابقت ندارد.",
  },
  // Settings.tsx
  settings: {
    appearance: "ظاهر",
    theme: "تم",
    themeHint: "تم تیره برای تلویزیون مناسب است؛ تم روشن برای اتاق روشن.",
    dark: "تیره",
    light: "روشن",
    scheme: "طرح رنگ",
    schemeHint: "رنگ تأکید در سراسر برنامه.",
    schemes: { abyss: "اعماق", ember: "جرقه", moss: "خزه", cobalt: "کبالت", dusk: "غروب", rose: "گل سرخ", sand: "شن", volt: "ولتاژ", mono: "تک‌رنگ" },
    advanced: "گزینه‌های پیشرفته",
    advancedOpen: "همیشه نمایش گزینه‌های پیشرفته",
    advancedHint: "همهٔ بسته‌ها و فرمت‌ها را بدون «بیشتر» نشان می‌دهد و همهٔ بخش‌های جمع‌شده را باز نگه می‌دارد. برای کوتاه نگه داشتن «ساخت»، آن را خاموش کنید.",
    showPacks: "نمایش انتخاب بسته‌ها",
    showPacksHint: `امکان بسته‌بندی بازی با ${iso("ZSTD")} یا ${iso("LZ4")} را در «ساخت» می‌دهد. با «همیشه نمایش گزینه‌های پیشرفته» همیشه روشن است.`,
    systemPicker: "استفاده از انتخاب‌گر فایل سیستم",
    systemPickerHint: `هنگام انتخاب، پنجرهٔ فایل خود این رایانه را باز می‌کند. این پنجره دستگاه‌های جفت‌شده، ${iso("NAS")} و دیگر دستگاه‌های شبکه‌ای ذخیره‌شده در «اتصال» و نشانک‌ها را نشان نمی‌دهد؛ برای آن‌ها هنگام انتخاب، انتخاب‌گر داخلی هم پیشنهاد می‌شود.`,
    bundled: (version) => `${iso(version)} (همراه)`,
    replaceAmprEmu: `${iso("ampr_emu")} را با ${iso("ampr-emu-ng")} جایگزین کن`,
    installedGames: "نمایش بازی‌های نصب‌شده",
    installedGamesHint: `بازی‌های نصب‌شده (${iso("/user/app")}) را کنار ${iso("/data")} در انتخاب‌گرها و مدیر فایل فهرست می‌کند، تا ${iso("app.pkg")} یک ${iso("FPKG")} نصب‌شده بتواند منبع «ساخت» یا «ویرایش» باشد. فقط خواندنی: هیچ‌چیز آنجا تغییر یا حذف نمی‌شود. نسخهٔ ${iso("retail")} بازی قابل خواندن نیست.`,
    languageHint: "تا وقتی زبانی انتخاب کنید، زبان‌های سیستم.",
    outputGroup: "خروجی",
    outputDir: "پوشهٔ خروجی پیش‌فرض",
    outputDirHint: "بسته‌ها اینجا ذخیره می‌شوند. خالی: پوشهٔ بازی‌ای که باز می‌کنید.",
    outputDirNone: "همان پوشهٔ بازی",
    outputDirChoose: "انتخاب پوشه",
    outputDirClear: "پاک کردن",
    notificationsGroup: "PS5",
  },
  // JobList.tsx: a finished job's result
  result: {
    file: "خروجی",
    type: "نوع",
    size: "اندازه",
    files: "فایل‌ها",
    time: "زمان",
    verified: "صحت‌سنجی شده",
    verifiedFast: "صحت‌سنجی شده (سریع)",
    verifiedFull: "صحت‌سنجی شده (کامل)",
    notVerified: "هیچ بررسی‌ای گزارش نشده است",
    checks: "بررسی‌ها:",
    copy: "کپی جزئیات",
    copied: "کپی شد",
    copyFailed: "اینجا امکان کپی نیست",
    ofSource: (pct) => `${num(pct, 1)}% از فایل‌های بازی`,
    filesN: (n) => count(n, "فایل"),
    to: "نوشته‌شده در",
    took: (d) => `به مدت ${rtlIso(d)}`,
    kinds: {
      pkg: `${iso("FPKG")}: قابل نصب روی ${iso("PS5")} با پشتیبانی ${iso("FPKG")}`,
      exfat: `تصویر ${iso("exfat")}: ${iso("ShadowMount+")} آن را سوار می‌کند، قابل نوشتن`,
      ffpkg: `تصویر ${iso("ffpkg")} (${iso("UFS2")}): ${iso("ShadowMount+")} آن را سوار می‌کند، قابل نوشتن`,
      ffpfs: `تصویر ${iso("ffpfs")} (${iso("PFS")}): ${iso("ShadowMount+")} آن را سوار می‌کند`,
      ffpfsc: `تصویر ${iso("ffpfsc")} (${iso("PFS")} فشرده): ${iso("ShadowMount+")} آن را فقط برای خواندن سوار می‌کند`,
      folder: "پوشهٔ بازی",
    },
    zstdFolder: `پوشهٔ بسته‌بندی‌شده با ${iso("ZSTD")}`,
    lz4Folder: `پوشهٔ بسته‌بندی‌شده با ${iso("LZ4")}`,
    withPacks: (image, kind) => `${localizedText(image)}، فایل‌ها در بسته‌های ${iso(kind)}`,
    edited: (what) => `${localizedText(what)}، در همان‌جا تغییر یافت`,
    rebuilt: (what) => `${localizedText(what)}، بازسازی شد`,
    rebuiltNew: (what) => `${localizedText(what)}، فایل جدید`,
    extracted: "فایل‌های استخراج‌شده",
    transferred: "فایل‌های کپی‌شده",
    installed: `بسته به نصب‌کنندهٔ ${iso("PS5")} تحویل داده شد`,
  },
  // JobList.tsx: the log panel
  log: {
    lines: (n, of): string =>
      of === undefined
        ? count(n, "خط")
        : plural(of, { one: `${num(n)} از ${num(of)} خط`, other: `${num(n)} از ${num(of)} خط` }),
    filter: "صافی",
    copy: "کپی",
    copied: "کپی شد",
    copyFailed: "کپی ناموفق بود",
    save: "ذخیره",
    clear: "پاک کردن",
    cleared: "پاک شد",
  },
  // common.tsx: the source card's fact chips
  sourceChips: {
    sdk: (v) => `${iso(`SDK ${v}`)}`,
    firmware: (v) => `${iso(`FW ${v}+`)}`,
  },
  // prefs.tsx: Advanced's badge
  advanced: {
    changed: "تغییر‌یافته",
    defaults: "پیش‌فرض‌ها",
  },
  // build/*: the Build screen
  build: {
    summary: "خلاصه",
    addToQueue: "افزودن به صف",
    queued: "به صف افزوده شد",
    openQueue: "باز کردن «صف»",
    started: (name) => `در حال ساخت ${iso(name)}`,
    dlcLeftOut: (n) =>
      localePlural(n, {
        one: `${num(n)} ${iso("DLC")} در این بسته نیست. آن را جداگانه بسازید.`,
        other: `${num(n)} ${iso("DLC")} در این بسته نیست. آن‌ها را جداگانه بسازید.`,
      }),
    space: (free, dir, needed) => (
      <>
        {iso(free)} در <span className="path">{iso(dir)}</span> آزاد است، حدود {iso(needed)} لازم است
      </>
    ),
    needed: (needed) => `حدود ${iso(needed)} لازم است`,
    spaceRaw: "فضا طوری بررسی می‌شود که انگار هیچ‌چیز فشرده نشده است.",
    estimate: "تخمین",
    advanced: "گزینه‌های پیشرفته",
    options: "گزینه‌ها",
    fastVerify: "صحت‌سنجی سریع: همهٔ ساختارها بررسی می‌شوند و نمونه‌ای از داده‌ها دوباره خوانده می‌شود.",
    fullVerify: "صحت‌سنجی کامل: هر بایت دوباره خوانده می‌شود.",
    deleted: "منبع پس از ساخت موفق حذف می‌شود. بدون بازگردانی.",
    zstdBackport: `دارایی‌های این بازی با ${iso("ZSTD")} بسته‌بندی شده‌اند و فهرست ${iso("ZSTD")} شامل بک‌پورت است: یک‌بار بدون بسته‌ها بسازید، سپس بک‌پورت را حذف کنید.`,
    lz4Backport: `دارایی‌های این بازی با ${iso("LZ4")} بسته‌بندی شده‌اند و فهرست ${iso("LZ4")} شامل بک‌پورت است: یک‌بار بدون بسته‌ها بسازید، سپس بک‌پورت را حذف کنید.`,
    backportLeftOut: (n) =>
      plural(n, {
        zero: `${num(n)} کتابخانهٔ بک‌پورت از ${iso("fakelib/")} کنار گذاشته می‌شود.`,
        one: `یک کتابخانهٔ بک‌پورت از ${iso("fakelib/")} کنار گذاشته می‌شود.`,
        other: `${num(n)} کتابخانهٔ بک‌پورت از ${iso("fakelib/")} کنار گذاشته می‌شوند.`,
      }),
    dlcMoved: "ابزارهای بیشتری در «میز کار» در دسترس است.",
    dlcOpen: `باز کردن بسته‌های ${iso("DLC")}`,
    checkProblem: (path, detail) => (
      <>
        : {path !== null && !detail.includes(path) && <span className="path">{iso(path)} </span>}
        {iso(detail)}
      </>
    ),
    checkStale: (time) => `بررسی بازی در ${rtlIso(time)} انجام شد، پیش از آخرین تغییر بازی`,
    checkMore: (n) => plural(n, { one: "و یک مشکل دیگر", other: `و ${num(n)} مشکل دیگر` }),
    checkedAt: (time, n) =>
      plural(n, {
        one: `بررسی بازی در ${rtlIso(time)} انجام شد، پیش از یک ویرایش در انتظار`,
        other: `بررسی بازی در ${rtlIso(time)} انجام شد، پیش از ${num(n)} ویرایش در انتظار`,
      }),
    fromWorkbench: "از «میز کار»",
    experimental: "آزمایشی",
    wbRemove: "حذف",
    wbLeaveOut: (n, names) =>
      plural(n, {
        zero: `${num(n)} زبان از ساخت کنار گذاشته می‌شود: ${iso(names)}`,
        one: `یک زبان از ساخت کنار گذاشته می‌شود: ${iso(names)}`,
        other: `${num(n)} زبان از ساخت کنار گذاشته می‌شوند: ${iso(names)}`,
      }),
    wbFiles: (n, size) => `${count(n, "فایل جداگانه")}، ${iso(size)}. منبع آن‌ها را نگه می‌دارد: فقط ساخت آن‌ها را کنار می‌گذارد.`,
    wbSummary: (n, size, names) =>
      plural(n, {
        zero: `${num(n)} زبان (${iso(size)}) از ساخت کنار گذاشته می‌شود: ${iso(names)}`,
        one: `یک زبان (${iso(size)}) از ساخت کنار گذاشته می‌شود: ${iso(names)}`,
        other: `${num(n)} زبان (${iso(size)}) از ساخت کنار گذاشته می‌شوند: ${iso(names)}`,
      }),
    wbDeletes: (n) => `«حذف منبع» همچنین ${count(n, "فایل کنار گذاشته‌شده")} را برای همیشه حذف می‌کند: هیچ خروجی‌ای آن‌ها را ندارد.`,
    wbLeftOut: (size) => `حجم زبان‌های کنار گذاشته‌شده: ${iso(size)}`,
    ps4WholeTitle: "بازی دامپ‌شده همراه به‌روزرسانی",
    ps4WholeSwitch: "این کل بازی است، با به‌روزرسانیِ نصب‌شده",
    ps4WholeHint: "فقط وقتی روشن کنید که منبع کل بازی را دارد: به‌روزرسانی به‌تنهایی بسیار کوچک‌تر از بازی است.",
    ps4WholeBlocked: `ساخت ممکن نیست: منبع به‌عنوان به‌روزرسانی ${iso("PS4")} علامت خورده است. اگر کل بازی با به‌روزرسانیِ نصب‌شده است، کلید بالا را روشن کنید؛ وگرنه آن را در «ویرایش» باز کنید تا فایل‌هایش را استخراج کنید.`,
    ps4UpdateTitle: "اعمال به‌روزرسانی",
    ps4UpdateNone: "بدون به‌روزرسانی: ساخت همان بازی است.",
    ps4UpdatePickTitle: `فایل ${iso(".pkg")} به‌روزرسانی ${iso("PS4")}`,
    ps4UpdateLine: (title, version) => `${iso(title)} · ${iso(version)}`,
    ps4UpdateNotUpdate: `آن بسته به‌روزرسانی ${iso("PS4")} نیست.`,
    ps4UpdateSummary: (version) => `به‌روزرسانی ${iso(version)} در بازی ادغام می‌شود: خروجی بازی در نسخهٔ ${iso(version)} است.`,
    packsTitle: "مقصد",
    packs: "بسته‌ها",
    more: "بیشتر",
    moreTip: "فرمت‌های بیشتر",
    cards: {
      folder: `فایل‌های عادی، قابل کپی در هر جا، قابل اجرا با ${iso("ShadowMount+")}`,
      pkg: `مانند بستهٔ بازی روی ${iso("PS5")} نصب می‌شود`,
      exfat: `تصویر ${iso("exfat")} با ${iso("ShadowMount+")} سوار می‌شود و روی رایانه باز می‌شود`,
      ffpkg: `تصویر ${iso("ffpkg")} (${iso("UFS2")}) برای ${iso("ShadowMount+")}، امکان سوار شدن قابل نوشتن`,
      ffpfs: `تصویر ${iso("ffpfs")} (${iso("PFS")}) بدون فشرده‌سازی، فقط با نام فایل‌های ${iso("ASCII")}`,
      ffpfsc: `تصویر ${iso("ffpfsc")} (${iso("PFS")} فشرده): کوچک‌ترین تصویر، همیشه فقط برای خواندن سوار می‌شود`,
      lz4: `دارایی‌های بسته‌بندی‌شده با ${iso("LZ4")}، پوشهٔ عادی`,
    },
    zstdFolderCard: `دارایی‌های بسته‌بندی‌شده با ${iso("ZSTD")}، پوشهٔ عادی`,
    packCards: {
      nonePlain: "فایل‌های بازی همان‌طور که هستند",
      unpack: "بسته‌ها به‌صورت فایل‌های عادی بازنویسی می‌شوند",
      keepZstd: `بسته‌های ${iso("ZSTD")} بایت‌به‌بایت نگه داشته می‌شوند`,
      keepLz4: `بسته‌های ${iso("LZ4")} بایت‌به‌بایت نگه داشته می‌شوند`,
      zstd: `بازی کوچک‌تر، بارگذاری سریع‌تر، با ${iso("ampr-emu-ng")}`,
      repackZstd: `بسته‌های ${iso("LZ4")} رمزگشایی و با ${iso("ZSTD")} دوباره بسته‌بندی می‌شوند`,
      lz4: `دارایی‌ها با ${iso("LZ4")} و ${iso("ampr-emu-ng")} بسته‌بندی می‌شوند`,
      repackLz4: `بسته‌های ${iso("ZSTD")} رمزگشایی و با ${iso("LZ4")} دوباره بسته‌بندی می‌شوند`,
    },
    naming: "خروجی: در حال ساخت نام",
    output: (name, dir) => (
      <>
        خروجی: <b className="path">{iso(name)}</b> در <span className="path">{iso(dir)}</span>
      </>
    ),
    choices: { none: "هیچ", zstd: `${iso("ZSTD")}`, lz4: `${iso("LZ4")}` },
    levelLabel: (level, engine, n) => `${rtlIso(level)}، ${iso(engine)} ${num(n)}`,
    sumKeepZstd: `بسته‌های ${iso("ZSTD")} بایت‌به‌بایت نگه داشته می‌شوند.`,
    sumKeepLz4: `بسته‌های ${iso("LZ4")} بایت‌به‌بایت نگه داشته می‌شوند.`,
    sumKeepPlain: "فایل‌های بازی همان‌طور تبدیل می‌شوند.",
    sumUnpack: (engine) => `بسته‌های ${iso(engine)} به‌صورت فایل‌های عادی بازنویسی می‌شوند.`,
    sumPack: (engine, level) => `فایل‌های بازی در حجم‌های ${iso(engine)} (${rtlIso(level)}) بسته‌بندی می‌شوند.`,
    sumRepack: (from, to, level) => `بسته‌های ${iso(from)} رمزگشایی و با ${iso(to)} (${rtlIso(level)}) دوباره بسته‌بندی می‌شوند.`,
    sumRules: (name) => `قواعد سفارشی ${iso(name)} تعیین می‌کنند کدام فایل‌ها بسته‌بندی شوند.`,
    ps4Pkg: `${iso("PS4")} ${iso("FPKG")}`,
    ps4Note: `بازی ${iso("PS4")}: بدون بسته‌ها، بک‌پورت یا محیط اجرایی ${iso("AMPR")}؛ ${iso("FPKG")} یک بستهٔ ساختگی ${iso("PS4")} می‌سازد.`,
    sumInside: (format, level) => `داخلی: ${iso(format)}، سطح ${iso("zlib")} ${num(level)}.`,
    ngInstalled: `${iso("ampr-emu-ng")} در ${iso("fakelib/libSceAmpr.sprx")} نصب می‌شود.`,
    ngReplaced: (old) => `${iso(old)} بازی با ${iso("ampr-emu-ng")} جایگزین می‌شود.`,
    ngReplacedTrace: `محیط اجرایی ردیابی قدیمی بازی با ${iso("ampr-emu-ng")} جایگزین می‌شود.`,
    ngKept: (old) => `${iso(old)} بازی نگه داشته می‌شود.`,
    ngUpdated: (v) => `${iso(`ampr-emu-ng${v}`)} بازی با نسخهٔ همراه جایگزین می‌شود.`,
    ngSame: (v) => `${iso(`ampr-emu-ng${v}`)} بازی نگه داشته می‌شود.`,
    pkgNoRuntime: `محیط اجرایی ${iso("AMPR")} در ${iso("FPKG")} گنجانده نمی‌شود: بارگذار کنسول آن را فراهم می‌کند.`,
    recommended: "پیشنهادشده",
    stripDlcEmu: `کنار گذاشتن شبیه‌ساز ${iso("DLC")}`,
    stripDlcEmuHint: `${iso("dlc_emu.ini")}، ماژول‌های شبیه‌ساز ${iso("DLC")} در ${iso("fakelib")} و پوشه‌های ${iso("DLC")} را از ساخت کنار می‌گذارد. ${iso("DLC")} را با «بسته‌های ${iso("DLC")}» در «میز کار» بسازید.`,
    resultTitle: "پس از ساخت (تقریبی)",
    resultNow: "بازی اکنون",
    resultCustomRules: "قواعد سفارشی: بدون تخمین",
    backportTitle: "بک‌پورت",
    backportNone: "بک‌پورتی در این بازی نیست.",
    backportPlain: "فقط برای تبدیل عادی: بدون ساخت یا خروج از بسته‌بندی.",
  },
  // TransferPane.tsx: one device's pane of the Transfer screen
  transfer: {
    pane: (device) => `فایل‌های ${iso(device)}`,
    roots: "درایو‌ها",
    location: "موقعیت",
    up: "بالا",
    upTip: "یک پوشه به بالا",
    refresh: "تازه‌سازی",
    filter: "صافی بر اساس نام",
    filterLabel: "صافی این پوشه بر اساس نام",
    inFolder: (dirs, files) => `${count(dirs, "پوشه")}، ${count(files, "فایل")}`,
    matches: (n) => count(n, "نتیجه"),
    firstOf: (max, n) => `${num(max)} مورد اول از ${num(n)}`,
    truncated: "این پوشه بیش از 10,000 مورد دارد: فقط 10,000 مورد اول فهرست می‌شوند.",
    name: "نام",
    size: "اندازه",
    select: (name) => `انتخاب ${iso(name)}`,
    open: (name) => `باز کردن ${iso(name)}`,
    selected: (n) => count(n, "مورد انتخاب‌شده"),
    clear: "پاک کردن",
    clearTip: "پاک کردن انتخاب",
    dragItems: (n) => count(n, "مورد"),
    dropHere: (path) => `برای ارسال به ${iso(path)} رها کنید`,
    notHere: "برای ارسال فایل‌ها اینجا، یک پوشه باز کنید.",
    emptyFolder: "این پوشه خالی است.",
    noMatch: (f) => `هیچ چیزی اینجا با «${iso(f)}» مطابقت ندارد.`,
    noRoots: "هیچ درایوی برای مرور در دسترس نیست.",
    cantList: "باز کردن این پوشه ممکن نیست:",
    loading: "در حال بارگذاری",
    link: "پیوند",
    linkTip: "پیوند: قابل باز کردن است، اما اینجا نمی‌توان آن را انتخاب کرد",
    mounted: "سوارشده",
    mountedTip: `توسط ${iso("ShadowMount+")} سوار شده است: بازی را متوقف کنید و ${iso("ShadowMount+")} را خاموش کنید تا بتوانید آن را انتخاب کنید`,
    withTitle: "انتقال با",
    loadingDevices: "در حال بارگذاری دستگاه‌ها",
    noneHint: `یک ${iso("Dump Forge")} دیگر را جفت کنید یا از «اتصال» یک ${iso("NAS")} اضافه کنید، یا یک دستگاه ذخیره‌شده را فعال کنید.`,
    openConnect: "باز کردن «اتصال»",
    deviceOffline: (device) => `${iso(device)} آفلاین است. فایل‌هایش وقتی برگردد دوباره نمایش داده می‌شوند.`,
    copyTo: (n, device) => `کپی ${count(n, "مورد")} به ${iso(device)}`,
    copyNoFolder: (device) => `برای کپی، یک پوشه روی ${iso(device)} باز کنید.`,
    installOn: (device) => `نصب روی ${iso(device)}`,
    dropFiles: "برای بارگذاری فایل‌ها اینجا رها کنید",
    uploadInto: (folder) => `آن‌ها به ${iso(folder)}، پوشهٔ نمایش‌داده‌شده روی این دستگاه، می‌روند.`,
    uploadNoFolder: "برای بارگذاری، یک پوشه روی این دستگاه باز کنید.",
    foldersLeftOut: (names) => `پوشه‌ها بارگذاری نمی‌شوند، فقط فایل‌ها: ${iso(names)}.`,
    downloadFiles: (n) => plural(n, { one: "دانلود یک فایل", other: `دانلود ${num(n)} فایل` }),
    downloadNone: "برای دانلود، فایل‌هایی را روی این دستگاه انتخاب کنید (پوشه‌ها دانلود نمی‌شوند).",
  },
  // api.ts: prettyDuration, whole per language
  duration: { s: (s) => `${num(s)} ث`, ms: (m, s) => `${num(m)} د ${num(s)} ث`, hm: (h, m) => `${num(h)} س ${num(m)} د` },
};

export default fa;
