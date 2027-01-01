# Product Requirements Document: wget

**Command-line download and website mirroring tool**

| | |
|---|---|
| Version | 1.0 |
| Date | 24 December 2026 |
| Prepared by | Development team: Efi, Katerina, Marios, Theo |

## 1. Executive summary

`wget` is a command-line tool that retrieves content from the web without user interaction. It
downloads single files or lists of files, controls how much bandwidth it uses, runs in the
background when asked, and copies whole websites so that they can be viewed offline.

## 2. Objectives

- Give users a reliable way to download files from a terminal.
- Keep users informed of what is being downloaded, how far it has got and how long remains.
- Let users control where files go and how much bandwidth is used.
- Produce local copies of websites that can be browsed without a network connection.

## 3. Users and use cases

| As a user who | I want to | so that |
|---|---|---|
| needs a file | download it from its address | I have it on my computer |
| organises files | choose its name and folder | I can find it later |
| shares a connection | limit the download speed | other traffic keeps working |
| downloads large files | run the download in the background | my terminal stays free |
| needs many files | give a list of addresses | they download together |
| works offline | copy a website | I can browse it later |

## 4. Scope

**In scope:** downloading over HTTP and HTTPS; renaming and choosing the destination; speed
limiting; background downloads; concurrent downloads from a list; website mirroring with file
type and folder filters and offline link conversion.

**Out of scope:** FTP; proxy support; downloading or running website scripts; a graphical
interface; any option not described in this document.

## 5. Functional requirements

### 5.1 Single file download

`./wget <url>`

- Downloads the file and saves it in the current folder under the name in the address. An
  address with no file name is saved as `index.html`.
- Proceeds only when the server answers `200 OK`. Otherwise it shows the status received, shows
  an error and saves nothing.
- Reports, in this order: start time, server status, content size, destination, progress,
  completion and finish time.
- Times use the format `yyyy-mm-dd hh:mm:ss`.
- Size is shown in bytes and rounded to MB or GB (1 MB = 1,000,000 bytes). If the server does
  not state a size, the size is reported as unknown and the download continues.
- A file that already has the same name is replaced.

```
start at 2017-10-14 03:46:06
sending request, awaiting response... status 200 OK
content size: 56370 [~0.06MB]
saving file to: ./EMtmPFLWkAA8CIS.jpg
 55.05 KiB / 55.05 KiB [=================] 100.00% 1.24 MiB/s 0s

Downloaded [https://pbs.twimg.com/media/EMtmPFLWkAA8CIS.jpg]
finished at 2017-10-14 03:46:07
```

**Acceptance criteria**
- These download completely:
  `https://pbs.twimg.com/media/EMtmPFLWkAA8CIS.jpg`,
  `https://golang.org/dl/go1.16.3.linux-amd64.tar.gz`,
  `https://assets.01-edu.org/wgetDataSamples/Sample.zip`, and any other valid file address.
- Every item of information listed above is displayed.

### 5.2 Progress display

- While downloading, shows the amount received (KiB or MiB), the total, a progress bar, the
  percentage, the speed and the time remaining.
- The display advances smoothly and keeps pace with the download.

**Acceptance criteria:** all items are visible and update steadily during the download of a
large file.

### 5.3 File name and destination

- `-O=<name>` saves the file under the given name.
- `-P=<folder>` saves the file in the given folder. `~` means the user's home folder.
- The two options can be combined.

**Acceptance criteria**
- `-O=test_20MB.zip` creates `test_20MB.zip`.
- `-O=test_20MB.zip -P=~/Downloads/` creates it in the Downloads folder.

### 5.4 Speed limit

- `--rate-limit=<value>` limits the total download speed. The value takes `k` (1,000 bytes per
  second) or `M` (1,000,000 bytes per second), for example `400k` or `2M`.

**Acceptance criteria:** with limits of `300k`, `700k` and `2M`, the speed always stays below
the limit.

### 5.5 Multiple downloads

- `-i=<file>` downloads every address listed in the file, one per line.
- The downloads run at the same time, and each file is reported as it finishes.
- A failed address is reported and does not stop the others.
- Every listed file is kept: if two addresses in the list share a file name, the second is saved
  as `name.1`.

**Acceptance criteria:** all listed files arrive, and the order in which they finish shows that
they were downloaded concurrently.

### 5.6 Background download

- `-B` starts the download in the background and returns the terminal immediately.
- The only message on screen is `Output will be written to "wget-log".`
- The file `wget-log` records the download and replaces any earlier log.

```
start at 2017-10-14 03:46:06
sending request, awaiting response... status 200 OK
content size: 56370 [~0.06MB]
saving file to: ./EMtmPFLWkAA8CIS.jpg
Downloaded [https://pbs.twimg.com/media/EMtmPFLWkAA8CIS.jpg]
finished at 2017-10-14 03:46:07
```

**Acceptance criteria:** nothing else appears on screen, the log follows this structure and the
file is downloaded completely.

### 5.7 Website mirroring

- `--mirror <url>` copies the website into a folder named after its domain, keeping the site's
  folder structure.
- Starting from the given address, it follows the `href` and `src` references of `a`, `link` and
  `img` tags, and the files referred to by CSS, repeating this for every new page.
- Only content belonging to the same website is downloaded.
- A page address ending in `/` is saved as `index.html`.
- A file that cannot be downloaded is reported and mirroring continues.

**Acceptance criteria**
- `https://trypap.com/` produces `css`, `img` and `index.html`.
- `https://oct82.com/`, `https://theuselessweb.com/` and any other website are
  mirrored, and `index.html` opens in a browser.

### 5.8 Mirroring filters

| Option | Behaviour |
|---|---|
| `--reject=<list>` or `-R=<list>` | skips files ending in any of the listed suffixes |
| `--exclude=<list>` or `-X=<list>` | skips the listed folders and everything in them |

**Acceptance criteria**
- `--mirror --reject=gif https://oct82.com/` produces a copy with no GIF files.
- `--mirror -X=/img https://trypap.com/` produces `css` and `index.html`.

### 5.9 Offline link conversion

- `--convert-links`, used with `--mirror`, rewrites links to downloaded files so that they point
  to the local copies.

**Acceptance criteria:** after `--mirror --convert-links http://corndog.io/`, the site works
when `index.html` is opened in a browser.

## 6. Non-functional requirements

| Area | Requirement |
|---|---|
| Performance | downloads run efficiently; no resource is requested more than once in a run |
| Usability | every error states what went wrong |
| Quality | the code follows recognised good practice and is covered by automated tests |
| Delivery | a compiled command-line program, run as `./wget` |

## 7. Assumptions, dependencies and limitations

- The user has network access and permission to write to the destination folder.
- Availability and content of third-party websites are outside the product's control.
- Because scripts are not downloaded, features of a website that depend on them will not work in
  the offline copy.

## 8. Success and release criteria

The product is ready for release when every acceptance criterion in this document passes.
