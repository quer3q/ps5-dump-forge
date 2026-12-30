<p align="center"><img src="app/src-tauri/icons/128x128@2x.png" width="128" alt="لوگوی PS5 Dump Forge"></p>

<p align="center" dir="ltr"><a href="README.md">English</a> | <a href="README.ru.md">Русский</a> | <a href="README.zh.md">简体中文</a> | <a href="README.fa.md">فارسی</a></p>

<div dir="rtl" align="right">

<p dir="rtl" align="right">یادداشت: نسخهٔ انگلیسی <span dir="ltr"><code>README.md</code></span> مرجع اصلی و به‌روز این مستندات است؛ ممکن است ترجمهٔ فارسی با تغییرات جدید پروژه با کمی تأخیر به‌روزرسانی شود.</p>

<span dir="ltr">PS5 Dump Forge</span> روی <span dir="ltr">PS5</span>، <span dir="ltr">Windows</span>، <span dir="ltr">macOS</span> و <span dir="ltr">Linux</span> اجرا می‌شود. بازی‌ها را در همهٔ فرمت‌ها تبدیل و ویرایش می‌کند: پوشه‌ها، <span dir="ltr">`exfat`</span>، <span dir="ltr">`ffpkg`</span>، <span dir="ltr">`ffpfs`</span>، <span dir="ltr">`ffpfsc`</span> و بسته‌های <span dir="ltr">`FPKG`</span> (<span dir="ltr">`.pkg`</span>).
همچنین بازی‌ها را مستقیماً از آرشیوهای <span dir="ltr">`zip`</span>، <span dir="ltr">`7z`</span> و <span dir="ltr">`rar`</span> می‌خواند و دارایی‌های بازی را در بسته‌های <span dir="ltr">`zstd`</span> و <span dir="ltr">`LZ4`</span> بسته‌بندی می‌کند.

فایل‌ها را بین دستگاه‌ها انتقال می‌دهد و می‌تواند یک بازی را در حین انتقال (<span dir="ltr">on the fly</span>) از یک دستگاه به دستگاه دیگر تبدیل کند. رابط کاربری به 12 زبان در دسترس است.

| پلتفرم | محیط اجرا | آنچه دریافت می‌کنید |
|---:|---:|---:|
| **<span dir="ltr">PS5</span>** | با یک بارگذار <span dir="ltr">ELF</span> (<span dir="ltr">ELF loader</span>) | فایل <span dir="ltr">payload</span> (<span dir="ltr">`.elf`</span>)؛ رابط کاربری در هر مرورگری باز می‌شود |
| **<span dir="ltr">macOS</span>** | نسخهٔ 11 یا بالاتر، <span dir="ltr">Apple Silicon</span> یا <span dir="ltr">Intel</span> (برای هرکدام یک <span dir="ltr">`.dmg`</span>) | برنامه + <span dir="ltr">CLI</span> |
| **<span dir="ltr">Windows</span>** | نسخهٔ 10 یا 11 روی <span dir="ltr">x86-64</span>، نسخهٔ 11 روی <span dir="ltr">arm64</span> | برنامه + <span dir="ltr">CLI</span> |
| **<span dir="ltr">Linux</span>** | <span dir="ltr">x86-64</span> یا <span dir="ltr">arm64</span>، با <span dir="ltr">glibc 2.35+</span> (مثلاً <span dir="ltr">Ubuntu 22.04+</span>) | برنامه (<span dir="ltr">`.AppImage`</span>، بدون نیاز به نصب) + <span dir="ltr">CLI</span> با لینک ایستا (<span dir="ltr">static</span>) |

## ویژگی‌ها

- **هر منبع به هر مقصد**: داده‌ها بدون ساخت نسخهٔ موقت جریان می‌یابند، حتی برای ایمیج داخل یک <span dir="ltr">`.ffpfsc`</span> یا بازی داخل یک آرشیو.
- **آرشیو به‌عنوان منبع**: یک <span dir="ltr">`.zip`</span>، <span dir="ltr">`.7z`</span> یا <span dir="ltr">`.rar`</span> که یک بازی در آن باشد، درست مانند پوشه مرور، تبدیل یا بسته‌بندی می‌شود.
- **بسته‌بندی (<span dir="ltr">Pack</span>)**: دارایی‌های بازی را در زبانهٔ **ساخت** (<span dir="ltr">Build</span>) در بسته‌های <span dir="ltr">zstd</span> یا <span dir="ltr">LZ4</span> فشرده می‌کند و می‌تواند آن‌ها را دوباره باز کند. بازی بسته‌بندی‌شده مانند هر بازی دیگری به همهٔ فرمت‌ها تبدیل می‌شود.
- **بازی‌های <span dir="ltr">PS4</span>**: یک <span dir="ltr">`.pkg`</span>، پوشه یا ایمیج <span dir="ltr">PS4</span> نیز منبع به شمار می‌آید و به‌روزرسانی در بازی خودش ادغام می‌شود (پایین‌تر را ببینید).
- **ذخیره‌سازی (<span dir="ltr">Storage</span>)**: یک **مدیر فایل** (<span dir="ltr">File explorer</span>) برای تغییر نام، انتقال و حذف فایل‌ها و پوشه‌ها روی <span dir="ltr">PS5</span>، یک دستگاه جفت‌شده یا یک <span dir="ltr">NAS</span>.
- **زبانهٔ نصب (<span dir="ltr">Install</span>)**: بسته‌های <span dir="ltr">`.pkg`</span>، **از جمله بسته‌های <span dir="ltr">PS4</span>**، را گردآوری می‌کند و پس از یک تأیید همه را نصب می‌کند. این کار روی خود <span dir="ltr">PS5</span> انجام می‌شود، یا از رایانه روی یک <span dir="ltr">PS5</span> جفت‌شده که بسته‌ها را از شبکه می‌خواند.
- **میز کار (<span dir="ltr">Workbench</span>)**: **ویرایش فایل‌ها** (<span dir="ltr">Edit files</span>) فایل‌های یک بازی یا ایمیج را تغییر می‌دهد، یا بخشی از آن‌ها را از هر منبعی استخراج می‌کند. ابزارهای دیگر عبارت‌اند از **بررسی بازی** (<span dir="ltr">Dump check</span>)، **مقایسه** (<span dir="ltr">Compare</span>)، **زبان‌ها** (<span dir="ltr">Languages</span>)، **بازیابی فراداده** (<span dir="ltr">Restore metadata</span>)، **ساخت پچ** (<span dir="ltr">Make patch</span>)، **اعمال پچ** (<span dir="ltr">Apply patch</span>) و **بسته‌های <span dir="ltr">DLC</span>** (<span dir="ltr">DLC packages</span>). کارت بازی تصویر جلد، عنوان، فرم‌ور موردنیاز، فرم‌ور بک‌پورت (<span dir="ltr">`fakelib/`</span>)، <span dir="ltr">DLC</span> تعبیه‌شده و <span dir="ltr">`param.json`</span> را نشان می‌دهد و فایل‌های <span dir="ltr">`.part`</span> باقی‌مانده از کارهای قطع‌شده را فهرست می‌کند.
- **اتصال، انتقال و تبدیل در حین انتقال**: یک <span dir="ltr">Forge</span> دیگر یا یک <span dir="ltr">NAS</span> (<span dir="ltr">SMB</span>، <span dir="ltr">FTP</span>، <span dir="ltr">NFS</span>) که با **کشف خودکار** (<span dir="ltr">Autodiscovery</span>) پیدا می‌شود، هم منبع است و هم خروجی. مستقیماً بین دستگاه‌ها تبدیل کنید یا فایل‌ها را کپی کنید، بدون ساخت نسخهٔ موقت روی این دستگاه.
- **محتوای اضافی (<span dir="ltr">Additional content</span>)**: یک <span dir="ltr">DLC</span> یا به‌روزرسانی (بدون <span dir="ltr">`eboot.bin`</span> و با <span dir="ltr">`param.json`</span> معتبر) در همه‌جا برچسب می‌خورد، قابل ویرایش است و به پوشه یا <span dir="ltr">debug FPKG</span> تبدیل می‌شود.
- **سریع**: (و خشن).

## بازی‌های <span dir="ltr">PS4</span>

یک <span dir="ltr">`.pkg`</span> <span dir="ltr">PS4</span>، یا پوشه یا ایمیج یک بازی <span dir="ltr">PS4</span> (که <span dir="ltr">`sce_sys/param.sfo`</span> داشته باشد)، درست مانند یک بازی <span dir="ltr">PS5</span> منبع به شمار می‌آید.
چنین منبعی به پوشه، <span dir="ltr">`exfat`</span>، <span dir="ltr">`ffpkg`</span>، <span dir="ltr">`ffpfs`</span> یا <span dir="ltr">`ffpfsc`</span> تبدیل می‌شود و **<span dir="ltr">FPKG</span>** از آن یک بستهٔ <span dir="ltr">PS4</span> (<span dir="ltr">`.pkg`</span>) می‌سازد.
محتوای الحاقی (<span dir="ltr">add-on</span>) بازی <span dir="ltr">PS4</span> بستهٔ مستقل خودش باقی می‌ماند: آن را با **نصب** (<span dir="ltr">Install</span>) نصب کنید.
بسته‌های دارایی، بک‌پورت، محیط اجرایی <span dir="ltr">AMPR</span> و فرادادهٔ <span dir="ltr">Sony</span> مخصوص <span dir="ltr">PS5</span> هستند و برای بازی <span dir="ltr">PS4</span> ارائه نمی‌شوند.

به‌روزرسانی <span dir="ltr">PS4</span> را نمی‌توان به‌تنهایی تبدیل کرد، چون فقط فایل‌هایی را در خود دارد که تغییر داده است. آن را در مرحلهٔ **اعمال به‌روزرسانی** (<span dir="ltr">Apply update</span>) از زبانهٔ ساخت یا با **اعمال پچ** (<span dir="ltr">Apply patch</span>) در میز کار، در <span dir="ltr">`.pkg`</span> بازی خودش ادغام کنید. **اعمال پچ** به‌روزرسانیِ دامپ‌شده به‌صورت پوشه را هم می‌پذیرد.

## انتقال و تبدیل در حین انتقال

یک <span dir="ltr">Forge</span> جفت‌شده (رایانه یا <span dir="ltr">PS5</span>) و یک <span dir="ltr">NAS</span> ذخیره‌شده (<span dir="ltr">SMB</span>، <span dir="ltr">FTP</span> یا <span dir="ltr">NFS</span>)، مانند یک پوشهٔ محلی، هم منبع هستند و هم خروجی.

- **تبدیل در حین انتقال**: **ساخت** (<span dir="ltr">Build</span>) پوشه یا ایمیج بازی را از یک دستگاه می‌خواند و ایمیج، پوشه یا <span dir="ltr">debug FPKG</span> جدید را از راه شبکه روی دستگاهی دیگر می‌نویسد، بدون اینکه اول بازی روی این دستگاه کپی شود. ایمیج به‌صورت <span dir="ltr">`.part`</span> نوشته می‌شود، برای راستی‌آزمایی از راه شبکه بازخوانی می‌شود و سپس با تغییر نام در جای نهایی قرار می‌گیرد؛ پوشه فایل‌به‌فایل نوشته می‌شود. منبع <span dir="ltr">`.pkg`</span> یا آرشیو باید روی همین دستگاه باشد و <span dir="ltr">`.pkg`</span> <span dir="ltr">PS4</span> هم فقط روی همین دستگاه نوشته می‌شود.
- **انتقال فایل** (<span dir="ltr">File Transfer</span>، زبانهٔ **انتقال** (<span dir="ltr">Transfer</span>)) فایل‌ها و پوشه‌ها را از هر دستگاهی به پوشه‌ای روی هر دستگاه دیگر کپی می‌کند و داده‌ها از مسیر این دستگاه عبور می‌کنند. می‌تواند هم‌زمان با یک تبدیل اجرا شود و اندازهٔ هر فایل پس از رسیدن به مقصد بررسی می‌شود. اگر نامی از قبل در مقصد باشد، فقط پس از تأیید شما جایگزین می‌شود.
- **تلفن‌ها و مرورگرها**: در رابط کاربری وب، زبانهٔ **انتقال** فایل‌ها را از دستگاهی که مرورگر روی آن است بارگذاری می‌کند یا فایل‌ها را روی همان دستگاه دانلود می‌کند.

## بسته‌بندی: بسته‌های دارایی <span dir="ltr">zstd</span> و <span dir="ltr">LZ4</span>

در زبانهٔ **ساخت** (<span dir="ltr">Build</span>)، گزینهٔ **بسته‌ها** (<span dir="ltr">Packs</span>) دارایی‌های بازی را در بسته‌های <span dir="ltr">zstd</span> یا <span dir="ltr">LZ4</span> فشرده می‌کند (این گزینه را **نمایش انتخاب بسته‌ها** (<span dir="ltr">Show packs selection</span>) در **تنظیمات** (<span dir="ltr">Settings</span>) نشان می‌دهد). <span dir="ltr">Forge</span> همچنین یک محیط اجرایی (<span dir="ltr">ampr-emu-ng</span>، در <span dir="ltr">`fakelib/libSceAmpr.sprx`</span>) نصب می‌کند که این بسته‌ها را هنگام اجرای بازی روی کنسول می‌خواند. این روش برای هر بازی <span dir="ltr">PS5</span> کار می‌کند.

## ذخیره‌سازی

زبانهٔ **ذخیره‌سازی** (<span dir="ltr">Storage</span>) یک **مدیر فایل** (<span dir="ltr">File explorer</span>) است. بازی را در میز کار یا ساخت باز می‌کند و پس از تأیید شما آن را حذف می‌کند.

گزینهٔ **نصب** (<span dir="ltr">Install</span>) روی یک <span dir="ltr">`.pkg`</span> (در مدیر فایل، در زبانهٔ انتقال یا روی یک <span dir="ltr">PS5</span> جفت‌شده در زبانهٔ اتصال) آن را به زبانهٔ **نصب** اضافه می‌کند. آن زبانه کل فهرست را پس از یک تأیید نصب می‌کند.

## ویرایش بازی

ابزار **ویرایش فایل‌ها** (<span dir="ltr">Edit files</span>) در میز کار، فایل‌های بازی را فهرست می‌کند. می‌توانید نام آن‌ها را تغییر دهید یا حذفشان کنید و با **افزودن فایل** (<span dir="ltr">Add files</span>)، **افزودن پوشه** (<span dir="ltr">Add folder</span>) یا کشیدن و رها کردن روی فهرست، فایل و پوشه اضافه کنید (برای افزودن به داخل یک پوشه، روی ردیف همان پوشه رها کنید).
فایل هم‌نام پس از تأیید شما جایگزین می‌شود. تا وقتی **اعمال** (<span dir="ltr">Apply</span>) را نزنید چیزی تغییر نمی‌کند: **بازگردانی** (<span dir="ltr">Undo</span>) آخرین تغییر را برمی‌گرداند (رها کردن هم‌زمان چند فایل یک تغییر حساب می‌شود) و **صرف‌نظر از همه** (<span dir="ltr">Discard all</span>) همهٔ تغییرات را کنار می‌گذارد. موارد جدید، جایگزین‌شده و تغییرنام‌یافته نشان‌گذاری می‌شوند.

پیش از زدن اعمال، ویرایش فایل‌ها مشخص می‌کند که تغییرات چگونه انجام خواهند شد:

- **در همان‌جا** (<span dir="ltr">In place</span>): تغییرات مستقیماً داخل ایمیج نوشته می‌شوند. <span dir="ltr">`.exfat`</span> و <span dir="ltr">`.ffpkg`</span> هر تغییری را که در فضای آزاد ایمیج جا شود می‌پذیرند (ایمیج هرگز بزرگ‌تر نمی‌شود).
- **بازسازی** (<span dir="ltr">Rebuild</span>): ایمیجی جدید با همان فرمت و همراه با تغییرات شما در کنار ایمیج اصلی نوشته و راستی‌آزمایی می‌شود و سپس جای آن را می‌گیرد. اگر **نگه‌داشتن اصل** (<span dir="ltr">Keep the original</span>) روشن باشد، به‌جای جایگزینی، به‌صورت فایلی جدید ذخیره می‌شود.
- **تغییر مستقیم** (<span dir="ltr">Changed directly</span>): پوشهٔ بازی فایل‌به‌فایل تغییر می‌کند و راهی برای برگرداندن آن نیست.

## اتصال

زبانهٔ **اتصال** (<span dir="ltr">Connect</span>) این <span dir="ltr">Forge</span> را با <span dir="ltr">Forge</span> دیگری در شبکهٔ محلی جفت می‌کند. **کشف خودکار** (<span dir="ltr">Autodiscovery</span>) آن را پیدا می‌کند (در هر بار شروع برنامه هم اجرا می‌شود)، یا می‌توانید نشانی آن را در **افزودن دستگاه** (<span dir="ltr">Add a device</span>) وارد کنید. سپس وقتی هر دو صفحه همان شمارهٔ بررسی را نشان دادند، روی دستگاه دیگر اجازهٔ جفت‌سازی بدهید.
یک <span dir="ltr">NAS</span> (<span dir="ltr">SMB</span>، <span dir="ltr">FTP</span>، <span dir="ltr">NFS</span>) نیز به همین روش ذخیره می‌شود، اما بدون جفت‌سازی. اگر <span dir="ltr">NAS</span> با <span dir="ltr">IP</span> ذخیره شده باشد و بعداً با همان نام اما با نشانی جدید شناسایی شود، <span dir="ltr">Forge</span> نشانی ذخیره‌شده را به‌روزرسانی می‌کند.

دستگاه‌های جفت‌شده و ذخیره‌شده تا وقتی آنلاین هستند به‌صورت زبانه در انتخابگرهای فایل دیده می‌شوند. بازی‌هایشان قابل تبدیل است و پوشه‌هایشان می‌توانند خروجی بپذیرند، اما **ویرایش فایل‌ها** (<span dir="ltr">Edit files</span>) فقط امکان مرور آن‌ها و استخراج فایل از آن‌ها را فراهم می‌کند.
**انتقال فایل** (<span dir="ltr">File Transfer</span>) فایل‌ها و پوشه‌ها را بین هر دو دستگاه از این مجموعه کپی می‌کند.
گزینهٔ **نصب <span dir="ltr">pkg</span>** (<span dir="ltr">Install pkg</span>) در یک <span dir="ltr">PS5</span> جفت‌شده، فایل‌های <span dir="ltr">`.pkg`</span> این رایانه را به زبانهٔ نصب برای آن کنسول اضافه می‌کند و کنسول آن‌ها را از شبکه می‌خواند.

در برنامهٔ دسکتاپ، گزینهٔ **استفاده از انتخاب‌گر فایل سیستم** (<span dir="ltr">Use the system file picker</span>) در تنظیمات (به‌طور پیش‌فرض خاموش) به‌جای آن پنجرهٔ فایل خود رایانه را باز می‌کند. این پنجره دستگاه‌های جفت‌شده و <span dir="ltr">NAS</span> ذخیره‌شده را نشان نمی‌دهد؛ برای دسترسی به آن‌ها **انتخاب‌گر داخلی** (<span dir="ltr">Built-in picker</span>) را برگزینید.

در مرورگر، کد <span dir="ltr">QR</span> این زبانه همان صفحه را روی تلفن باز می‌کند و در آنجا می‌توانید با انتقال فایل، فایل‌ها را روی دستگاهی که صفحه را ارائه می‌دهد بارگذاری کنید یا از آن دانلود کنید.

در برنامهٔ دسکتاپ، بخش **<span dir="ltr">Dump Forge</span> روی <span dir="ltr">PS5</span>** (<span dir="ltr">Dump Forge on PS5</span>) برنامهٔ <span dir="ltr">Dump Forge</span> را با یک کلیک روی کنسول نصب می‌کند: نشانی کنسول را وارد کنید و **نصب روی <span dir="ltr">PS5</span>** (<span dir="ltr">Install on PS5</span>) را بزنید. برنامه نسخهٔ منتشرشده‌ای را که با نسخهٔ خودش مطابقت دارد (یا جدیدترین نسخه) از <span dir="ltr">GitHub</span> دانلود می‌کند و به بارگذار <span dir="ltr">ELF</span> کنسول می‌فرستد تا آن را اجرا کند. کنسول به اینترنت نیاز ندارد.
گزینهٔ **ارسال <span dir="ltr">payload</span>** (<span dir="ltr">Send a payload</span>) هر فایل <span dir="ltr">ELF</span> دیگری را به همین روش از رایانه می‌فرستد. هر دو به یک بارگذار <span dir="ltr">ELF</span> نیاز دارند که روی شبکه گوش دهد (درگاه 9021).

## دانلود و اجرا

هر دانلود در صفحهٔ <span dir="ltr">Releases</span> یک تک‌فایل است، نه آرشیو: برنامهٔ مناسب سیستم و معماری شما (<span dir="ltr">arm64</span> یا <span dir="ltr">x86-64</span>)، یا ابزار خط فرمان مستقل <span dir="ltr">`ps5-dump-forge-cli-<version>-<os>-<arch>`</span>.
چیزی برای نصب وجود ندارد. برنامه جز فایل‌هایی که خودتان می‌خواهید، فقط داده‌های <span dir="ltr">WebView</span> خودش و داده‌های زبانهٔ اتصال (کلید این دستگاه و دستگاه‌های ذخیره‌شده) را می‌نویسد.

برنامه و صفحهٔ کنسول در هر بار شروع، <span dir="ltr">GitHub</span> را برای نسخهٔ جدیدتر بررسی می‌کنند و آن را پیشنهاد می‌دهند. **به‌روزرسانی** (<span dir="ltr">Update</span>) برنامهٔ دسکتاپ را در همان‌جا جایگزین و دوباره راه‌اندازی می‌کند (اگر پوشه قابل نوشتن نباشد، به‌جای آن دانلود را در مرورگر باز می‌کند). روی <span dir="ltr">PS5</span> هم <span dir="ltr">payload</span> جدید را دانلود می‌کند و به بارگذار <span dir="ltr">ELF</span> می‌سپارد.

### <span dir="ltr">PS5</span> (جیلبریک‌شده، با یک بارگذار <span dir="ltr">ELF</span>)

- **بارگذاری** با هر بارگذار <span dir="ltr">ELF</span>: فایل <span dir="ltr">`ps5-dump-forge-<version>-ps5.elf`</span> را به درگاه 9021 از <span dir="ltr">elfldr</span> بفرستید (<span dir="ltr">`nc -w 3 <ps5-ip> 9021 < ps5-dump-forge-<version>-ps5.elf`</span>)، یا مسیر فایل را در <span dir="ltr">`autoload.txt`</span> بارگذار خودکار (<span dir="ltr">autoloader</span>) قرار دهید، یا از **نصب روی <span dir="ltr">PS5</span>** (<span dir="ltr">Install on PS5</span>) در زبانهٔ اتصال برنامهٔ دسکتاپ استفاده کنید. یک اعلان خبر می‌دهد که <span dir="ltr">Dump Forge</span> اجرا شده است؛ سپس آن را از آیکنش باز کنید.
- **به‌روز نگه داشتن با <span dir="ltr">[ps5-payload-manager](https://github.com/itsPLK/ps5-payload-manager)</span>:** نشانی <span dir="ltr">`https://github.com/quer3q/ps5-dump-forge/releases/latest/download/payloads.json`</span> را به‌عنوان مخزن سفارشی اضافه کنید. هر نسخهٔ منتشرشده این کاتالوگ را همراه دارد (فایل <span dir="ltr">`.elf`</span> و <span dir="ltr">SHA-256</span> آن، که مدیر در هر دانلود بررسی می‌کند)؛ <span dir="ltr">`latest`</span> جدیدترین نسخه‌ای است که پیش‌انتشار (<span dir="ltr">pre-release</span>) نباشد. **به‌روزرسانی** (<span dir="ltr">Update</span>) خود <span dir="ltr">Dump Forge</span> نسخهٔ موجود در مدیر را تغییر نمی‌دهد: اگر مدیر، <span dir="ltr">Dump Forge</span> را هنگام بوت بارگذاری می‌کند، همان نسخه‌ای را اجرا می‌کند که آخرین بار خودش نصب کرده است؛ پس آن را در مدیر هم به‌روزرسانی کنید.
- **باز کردن رابط کاربری** از آیکن <span dir="ltr">Dump Forge</span>، یا در هر مرورگری روی همان شبکه: <span dir="ltr">`http://<ps5-ip>:8095`</span>. در مرورگر کنسول، **<span dir="ltr">L2</span>** / **<span dir="ltr">R2</span>** بین زبانه‌ها جابه‌جا می‌شوند.

### <span dir="ltr">macOS</span> (نسخهٔ 11 یا بالاتر)

فایل <span dir="ltr">`ps5-dump-forge-<version>-macos-arm64.dmg`</span> (برای <span dir="ltr">Apple Silicon</span>) یا <span dir="ltr">`...-macos-x86-64.dmg`</span> (برای <span dir="ltr">Intel</span>) را باز کنید و <span dir="ltr">PS5 Dump Forge</span> را به پوشهٔ <span dir="ltr">Applications</span> بکشید.

برنامه فقط امضای <span dir="ltr">ad-hoc</span> دارد (بدون <span dir="ltr">Apple Developer ID</span> و بدون <span dir="ltr">notarization</span>)؛ به همین دلیل <span dir="ltr">macOS</span> جلوی نخستین اجرا را می‌گیرد (با پیام <span dir="ltr">"PS5 Dump Forge is damaged"</span> یا <span dir="ltr">"cannot be opened"</span>). **یکی** از این دو روش را به کار ببرید:

1. **ترمینال (<span dir="ltr">Terminal</span>)** (در همهٔ نسخه‌های <span dir="ltr">macOS</span>)؛ دستور زیر را اجرا کنید و سپس روی برنامه دوبار کلیک کنید:

   <div dir="ltr" align="left">

   ```sh
   xattr -dr com.apple.quarantine "/Applications/PS5 Dump Forge.app"
   ```

   </div>

2. **تنظیمات سیستم (<span dir="ltr">System Settings</span>).** یک بار روی برنامه دوبار کلیک کنید و هشدار را ببندید؛ سپس در <span dir="ltr">System Settings → Privacy & Security</span> تا پیام مربوط به <span dir="ltr">PS5 Dump Forge</span> پایین بروید و روی **<span dir="ltr">Open Anyway</span>** کلیک کنید.

### <span dir="ltr">Windows</span> (نسخهٔ 10 یا 11 روی <span dir="ltr">x86-64</span>، نسخهٔ 11 روی <span dir="ltr">arm64</span>)

فایل <span dir="ltr">`ps5-dump-forge-<version>-windows-x86-64.exe`</span> یا <span dir="ltr">`...-windows-arm64.exe`</span> را اجرا کنید. برنامه از <span dir="ltr">Microsoft Edge WebView2 Runtime</span> استفاده می‌کند که <span dir="ltr">Windows 11</span> و بیشتر رایانه‌های <span dir="ltr">Windows 10</span> از قبل آن را دارند.
آن را در پوشه‌ای نگه دارید که اجازهٔ نوشتن در آن را دارید (نه <span dir="ltr">Program Files</span> و نه یک اشتراک شبکه)، چون داده‌های <span dir="ltr">WebView</span> خود را در پوشهٔ <span dir="ltr">`data/webview`</span> در کنار خودش نگه می‌دارد.
برنامه امضا نشده است، بنابراین <span dir="ltr">SmartScreen</span> ممکن است جلوی نخستین اجرا را بگیرد: روی **<span dir="ltr">More info</span>** و سپس **<span dir="ltr">Run anyway</span>** کلیک کنید.
اگر <span dir="ltr">WebView2</span> موجود نباشد یا خراب باشد، برنامه به شما می‌گوید چه باید کرد.


### <span dir="ltr">Linux</span> (<span dir="ltr">x86-64</span> یا <span dir="ltr">arm64</span>، با <span dir="ltr">glibc 2.35</span> یا بالاتر، مثلاً <span dir="ltr">Ubuntu 22.04</span> یا جدیدتر)

دستور <span dir="ltr">`chmod +x ps5-dump-forge-<version>-linux-x86-64.AppImage`</span> (یا <span dir="ltr">`...-linux-arm64.AppImage`</span>) را اجرا کنید و سپس برنامه را از پوشه‌ای که اجازهٔ نوشتن در آن را دارید اجرا کنید؛ داده‌های <span dir="ltr">WebView</span> خود را در پوشهٔ <span dir="ltr">`data/webview`</span> در کنار خودش نگه می‌دارد.
اگر <span dir="ltr">FUSE 2</span> (<span dir="ltr">`libfuse2`</span>) ندارید، آن را با <span dir="ltr">`--appimage-extract-and-run`</span> اجرا کنید.

### ابزار خط فرمان

<span dir="ltr">`ps5-dump-forge-cli-<version>-<os>-<arch>`</span> (در <span dir="ltr">Windows</span> با پسوند <span dir="ltr">`.exe`</span>) دانلود جداگانهٔ خودش را دارد؛ در <span dir="ltr">macOS</span> و <span dir="ltr">Linux</span> برای آن <span dir="ltr">`chmod +x`</span> را اجرا کنید.
نسخهٔ <span dir="ltr">Linux</span> به‌صورت ایستا (<span dir="ltr">static</span>) پیوند داده شده است، پس روی <span dir="ltr">NAS</span>، <span dir="ltr">Alpine</span> یا <span dir="ltr">glibc</span> قدیمی‌تر هم اجرا می‌شود.
فرمان <span dir="ltr">`update --install`</span> آن را با جدیدترین نسخه جایگزین می‌کند.

رابط کاربری وب کامل در آن گنجانده شده است، مثلاً برای <span dir="ltr">NAS</span> یا سروری بدون نمایشگر: <span dir="ltr">`ps5-dump-forge serve --root <folder>`</span> را اجرا کنید و <span dir="ltr">`http://<its-ip>:8095`</span> را در هر مرورگری باز کنید. <span dir="ltr">`--root`</span> پوشه‌ای است که مرورگر فایل از آن شروع می‌شود (برای پوشه‌های بیشتر آن را تکرار کنید) و <span dir="ltr">`--port`</span> پورت را تغییر می‌دهد. رمز عبوری در کار نیست، پس هر کسی در شبکه می‌تواند از آن استفاده کند.

مثال‌ها (با نام فایل تغییریافته به <span dir="ltr">`ps5-dump-forge`</span>):

<div dir="ltr" align="left">

```sh
./ps5-dump-forge inspect PPSA01234.exfat
./ps5-dump-forge convert ~/Games/PPSA01234 --to ffpkg      # folder | exfat | ffpkg | ffpfs | ffpfsc | pkg (debug FPKG)
./ps5-dump-forge convert ~/Games/PPSA01234 --to ffpfsc --inner ffpkg   # inner: ffpkg (default) | exfat | ffpfs
./ps5-dump-forge convert ~/Games/PPSA01234 --to ffpfsc --level 6        # zlib level 0 (store) .. 9 (smallest), default 6
./ps5-dump-forge convert ~/Games/PPSA01234 --to pkg --kraken fast       # smallest (default; fast on the PS5) | balanced | fast | stored
./ps5-dump-forge convert ~/Games/PPSA01234 --to exfat --full-verify     # check every byte, not a sample
./ps5-dump-forge convert Game.part1.rar --to ffpkg --password-stdin     # archive source; password from stdin
./ps5-dump-forge convert CUSA01234-update.pkg --patch-base CUSA01234.pkg --to pkg   # a PS4 update merged into its game
```

</div>

توضیح مثال‌ها، به ترتیب:

1. نمایش مشخصات یک ایمیج با <span dir="ltr">`inspect`</span>.
2. تبدیل پوشهٔ بازی با <span dir="ltr">`--to`</span>: مقصد می‌تواند <span dir="ltr">`folder`</span>، <span dir="ltr">`exfat`</span>، <span dir="ltr">`ffpkg`</span>، <span dir="ltr">`ffpfs`</span>، <span dir="ltr">`ffpfsc`</span> یا <span dir="ltr">`pkg`</span> (یعنی <span dir="ltr">debug FPKG</span>) باشد.
3. ایمیج داخلی <span dir="ltr">`ffpfsc`</span> با <span dir="ltr">`--inner`</span>: <span dir="ltr">`ffpkg`</span> (پیش‌فرض)، <span dir="ltr">`exfat`</span> یا <span dir="ltr">`ffpfs`</span>.
4. سطح <span dir="ltr">zlib</span> با <span dir="ltr">`--level`</span>: از <span dir="ltr">`0`</span> (ذخیرهٔ بدون فشرده‌سازی) تا <span dir="ltr">`9`</span> (کم‌حجم‌ترین)؛ پیش‌فرض <span dir="ltr">`6`</span> است.
5. سطح فشرده‌سازی <span dir="ltr">Kraken</span> با <span dir="ltr">`--kraken`</span>: <span dir="ltr">`smallest`</span> (پیش‌فرض؛ روی <span dir="ltr">PS5</span> پیش‌فرض <span dir="ltr">`fast`</span> است)، <span dir="ltr">`balanced`</span>، <span dir="ltr">`fast`</span> یا <span dir="ltr">`stored`</span>.
6. بررسی همهٔ بایت‌ها با <span dir="ltr">`--full-verify`</span>، نه فقط یک نمونه.
7. آرشیو به‌عنوان منبع؛ با <span dir="ltr">`--password-stdin`</span> رمز عبور از <span dir="ltr">stdin</span> خوانده می‌شود.
8. ادغام یک به‌روزرسانی <span dir="ltr">PS4</span> در بازی خودش با <span dir="ltr">`--patch-base`</span>.

## ساخت از کد منبع

به <span dir="ltr">Rust</span> (همان نسخه‌ای که <span dir="ltr">`rust-toolchain.toml`</span> تعیین کرده است؛ <span dir="ltr">rustup</span> آن را خودکار انتخاب می‌کند) و <span dir="ltr">Node.js</span> نیاز دارید:

<div dir="ltr" align="left">

```sh
cargo test --workspace --release
cd app && npm ci && npm run tauri dev
```

</div>

در <span dir="ltr">Linux</span>، برنامه به وابستگی‌های ساخت <span dir="ltr">WebKitGTK</span> برای <span dir="ltr">Tauri</span> هم نیاز دارد (نام بسته‌ها مربوط به <span dir="ltr">Debian/Ubuntu</span> و همان‌هایی است که <span dir="ltr">CI</span> نصب می‌کند):

<div dir="ltr" align="left">

```sh
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev patchelf file
```

</div>

فایل <span dir="ltr">payload</span> مخصوص <span dir="ltr">PS5</span> با <span dir="ltr">`ps5/build.sh`</span> در <span dir="ltr">Docker</span> ساخته می‌شود (روی هر میزبان <span dir="ltr">macOS</span> یا <span dir="ltr">Linux</span> که <span dir="ltr">Docker</span> و <span dir="ltr">Node</span> داشته باشد)؛ بقیهٔ دستورهای آن در <span dir="ltr">[ps5/README.md](ps5/README.md)</span> آمده است.

برای ساختار پروژه و قواعد فرمت‌ها <span dir="ltr">[AGENTS.md](AGENTS.md)</span> و برای سیستم طراحی رابط کاربری <span dir="ltr">[DESIGN.md](DESIGN.md)</span> را ببینید.

## سپاسگزاری

سپاس فراوان از **<span dir="ltr">[PhantomPtr](https://github.com/phantomptr)</span>** برای **<span dir="ltr">[ps5upload](https://github.com/phantomptr/ps5upload)</span>**. موتور <span dir="ltr">Rust</span> آن پیاده‌سازی مرجعی است که این پروژه فرمت‌های <span dir="ltr">PS5</span> را از آن آموخته است: سازنده و خوانندهٔ بستهٔ <span dir="ltr">FPKG</span> (شامل <span dir="ltr">PFS</span>، <span dir="ltr">PFSC</span>، <span dir="ltr">Kraken</span>، <span dir="ltr">CNT/FIH</span>، <span dir="ltr">PlayGo</span> و <span dir="ltr">debug license</span>) و خواننده‌های <span dir="ltr">exFAT</span> و <span dir="ltr">UFS2</span>. بسته‌های <span dir="ltr">Rust (crate)</span> آن به‌صورت <span dir="ltr">vendored</span> در همین مخزن قرار دارند (<span dir="ltr">`vendor/`</span>، <span dir="ltr">v13.1.18</span>).

سپاس فراوان از **<span dir="ltr">[drakmor](https://github.com/drakmor)</span>**، نویسندهٔ **<span dir="ltr">[ShadowMountPlus](https://github.com/drakmor/ShadowMountPlus)</span>**، برای بخش سوارسازی (<span dir="ltr">mount</span>) که این ابزار خروجی‌های سازگار با آن را تولید می‌کند و نیز برای کمک‌هایش در طول توسعه. از جملهٔ این کمک‌ها می‌توان به اسکریپت‌های ساخت ایمیج (<span dir="ltr">`mkexfat_macos.sh`</span> و نمونه‌های مشابه) اشاره کرد؛ ماژول‌های تولید فایل‌های <span dir="ltr">`.exfat`</span> و <span dir="ltr">`.ffpkg`</span> از قواعد اندازه‌گذاری و چیدمان این اسکریپت‌ها پیروی می‌کنند. همچنین راهنمای فرمت‌ها در <span dir="ltr">README</span> و یادداشت‌های انتشار <span dir="ltr">SMP</span>، و <span dir="ltr">ppr-patch</span> که نصب بسته‌های <span dir="ltr">`.pkg`</span> از نوع <span dir="ltr">debug</span> را ممکن می‌کند، از دیگر موارد کمک او هستند.

باز هم سپاس از **<span dir="ltr">[drakmor](https://github.com/drakmor)</span>** برای **<span dir="ltr">[ampr_emu](https://github.com/drakmor/ampr_emu)</span>** (<span dir="ltr">GPL-3.0-or-later</span>)، محیط اجرایی‌ای که نخستین بار امکان استفاده از بسته‌های دارایی <span dir="ltr">LZ4</span> را فراهم کرد. <span dir="ltr">Forge</span> اکنون فورکِ <span dir="ltr">Rust</span> آن، یعنی **<span dir="ltr">[ampr-emu-ng](https://github.com/quer3q/ampr-emu-ng)</span>** (نسخهٔ <span dir="ltr">v0.5.4</span>، همراه با آرشیو کد منبع آن در <span dir="ltr">`vendor/ampr-emu-ng/`</span>) را در خود دارد که هم بسته‌های <span dir="ltr">zstd</span> و هم <span dir="ltr">LZ4</span> را می‌خواند. **<span dir="ltr">[Lazy_AMPR](https://github.com/Nazky/Lazy_AMPR)</span>** از <span dir="ltr">Nazky</span> مرجعی برای راهبرد بسته‌بندی بود (بدون برداشتن کد). مجوزهای کتابخانهٔ <span dir="ltr">LZ4</span> و اجزایی که <span dir="ltr">ampr-emu-ng</span> در فایل اجرایی خود کامپایل می‌کند در <span dir="ltr">`THIRD-PARTY-NOTICES.md`</span> آمده است.

سپاس از **<span dir="ltr">[Xxcco](https://github.com/Xxcco)</span>** برای لوگو.

سپاسگزاری از مراجع دیگر در <span dir="ltr">`THIRD-PARTY-NOTICES.md`</span> آمده است.

## مجوز

<span dir="ltr">GPL-3.0-or-later</span>. فایل <span dir="ltr">`LICENSE`</span> را ببینید.

</div>

