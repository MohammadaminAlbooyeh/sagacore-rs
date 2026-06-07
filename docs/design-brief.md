# Topcoder Opportunities Design - Design Brief

## Material Design System Foundation

### Color Palette
- **Primary Blue:** #1976D2
- **Secondary Teal:** #00897B
- **Success Green:** #388E3C
- **Error Red:** #D32F2F
- **Warning Orange:** #F57C00
- **Info:** #0288D1
- **Neutral Gray 50:** #FAFAFA
- **Neutral Gray 100:** #F5F5F5
- **Neutral Gray 300:** #E0E0E0
- **Neutral Gray 500:** #9E9E9E
- **Neutral Gray 700:** #616161
- **Neutral Gray 900:** #212121

### Typography
- **Heading Font:** Figtree
- **Body Font:** Nunito Sans
- **Sizes:** 12px, 14px, 16px, 18px, 20px, 24px, 32px, 48px
- **Line Heights:** 1.5 (body), 1.3 (headings)
- **Font Weights:** Light (300), Regular (400), Medium (500), Bold (700)

### Component Standards
- **Border Radius:** 4px (buttons), 8px (cards)
- **Shadows:** Material Design elevation (0, 1, 4, 8)
- **Spacing:** 8px grid system (8, 16, 24, 32, 48px)
- **Icons:** Material Design Icons only

---

## SCREEN 1: Opportunities Listing (Desktop)

### Layout Structure
**Desktop (1680px total, 1200px content)**
```
┌────────────────────────────────────────────┐
│  HEADER (Navigation + Search)              │
├────────┬──────────────────────────────────┤
│ FILTER │  MAIN CONTENT AREA               │
│ PANEL  │  - Tabs/Segmented Control       │
│        │  - Sort dropdown                 │
│ (240px)│  - Opportunity Cards Grid        │
│        │  - Pagination                    │
└────────┴──────────────────────────────────┘
```

### Header Section
- **Topcoder Logo** (left)
- **"Opportunities"** heading
- **Search Bar** (with placeholder: "Search opportunities by name, track, skill...")
- **Primary CTA:** "Browse All" or active tab name (right)

### Left Filter Panel (240px)
```
FILTERS
━━━━━━━━━━━━━━━━━━━━━━
Opportunity Type
  ☐ Challenges
  ☐ Engagements
  ☐ Review Opportunities
  ☐ Copilot Opportunities

Track
  ☐ Development
  ☐ Design
  ☐ Data Science
  ☐ AI
  ☐ QA

Status
  ☐ Active
  ☐ Past

Prize Range
  ☐ $0-$500
  ☐ $500-$2,500
  ☐ $2,500+

Duration
  ☐ < 1 week
  ☐ 1-4 weeks
  ☐ > 4 weeks

Current Phase
  ☐ Registration
  ☐ Submission
  ☐ Review
  ☐ Complete

[Clear Filters]
```

### Tab/Segmented Control (Horizontal)
Show 5 tabs:
1. **All** (shows all opportunities)
2. **Challenges** (icon: target)
3. **Engagements** (icon: briefcase)
4. **Review Opportunities** (icon: eye)
5. **Copilot Opportunities** (icon: star)

### Sort Dropdown
- Most Recent
- Most Popular
- Prize: High to Low
- Prize: Low to High
- Closing Soon
- Newest Members

### Opportunity Card (Grid: 2-3 cards per row)
```
┌─────────────────────────────────┐
│ [ICON] [STATUS BADGE]       [♡]│
├─────────────────────────────────┤
│ Challenge Title (truncated)     │
│ Subtitle/Track                  │
├─────────────────────────────────┤
│ 🏆 Prize: $2,500                │
│ 📅 Ends in: 3 days              │
│ 👥 Registrants: 42              │
│ 🎯 Difficulty: Intermediate     │
├─────────────────────────────────┤
│ [Tags: Development, React, Node]│
├─────────────────────────────────┤
│         [LEARN MORE >]           │
└─────────────────────────────────┘
```

### Opportunity Type Indicators
- **Challenge:** Icon (target), Color: Blue
- **Task:** Icon (checkbox), Color: Green
- **Engagement:** Icon (briefcase), Color: Orange
- **Review Opportunity:** Icon (eye), Color: Purple
- **Copilot Opportunity:** Icon (star), Color: Teal
- **First2Finish:** Badge "F2F", Color: Red
- **Marathon Match:** Badge "MM", Color: Dark Blue

### Status Badges
- "Active" - Green badge
- "Past" - Gray badge
- "Registering" - Blue badge
- "In Progress" - Orange badge
- "Closed" - Red badge

### Empty State
```
┌─────────────────────────────────┐
│                                 │
│        🔍 No opportunities       │
│                                 │
│  Try adjusting your filters or  │
│  check back later               │
│                                 │
│      [Clear Filters]            │
└─────────────────────────────────┘
```

### No Results State
```
┌─────────────────────────────────┐
│                                 │
│  😅 No matches found            │
│                                 │
│  We couldn't find opportunities │
│  matching your search:          │
│  "AI React Framework"           │
│                                 │
│  Try:                           │
│  • Simplifying your search      │
│  • Removing filters             │
│  • Checking spelling            │
│                                 │
│      [Clear All]                │
└─────────────────────────────────┘
```

### Pagination
- Page numbers at bottom
- "Previous" / "Next" buttons
- "Showing 1-20 of 150 opportunities"

---

## SCREEN 2: Opportunities Listing (Mobile)

### Layout Structure
**Mobile (393px, min height 852px)**
```
┌──────────────────────┐
│ HEADER               │
│ - Logo + Menu icon   │
│ - Search            │
├──────────────────────┤
│ FILTERS (Collapsed)  │
│ > Show Filters [X]   │
├──────────────────────┤
│ TABS (Scrollable)    │
│ All | Challenges |...|
├──────────────────────┤
│ SORT DROPDOWN        │
├──────────────────────┤
│ CARDS (1 per row)    │
│ [Card]               │
│ [Card]               │
│ [Card]               │
├──────────────────────┤
│ PAGINATION           │
└──────────────────────┘
```

### Mobile Differences
- **Filter Panel:** Collapsed by default, tap to expand as bottom sheet
- **Tabs:** Horizontal scroll if needed
- **Cards:** Full width, single column
- **Spacing:** Reduced margins (16px instead of 24px)
- **Font Sizes:** Slightly smaller headings

---

## SCREEN 3: Challenge Details (Desktop)

### Layout Structure
**2-Column Layout (1680px total, 1200px content)**
```
┌────────────────────────────────────────────────┐
│ [← Back] Challenge Title                       │
├────────────┬────────────────────────────────────┤
│ LEFT       │ RIGHT COLUMN (Scrollable)         │
│ COLUMN     │ - Banner/CTA (Programs)           │
│ (400px)    │ - Details                         │
│            │ - Timeline                        │
│ - Tabs     │ - Requirements                    │
│ - Nav      │ - Prizes                          │
│            │ [REGISTER/JOIN CTA]               │
└────────────┴────────────────────────────────────┘
```

### Left Sidebar Navigation (Sticky)
```
CHALLENGE TABS
━━━━━━━━━━━━━━━━━━
Details       [currently selected, highlighted]
Registrants   [icon: 👥]
Submissions   [icon: 📤]
Dashboard     [icon: 📊]
Forum         [icon: 💬]
Winners       [icon: 🏆]
```

### Right Column - Details Tab Content

#### Banner Section (High Priority)
```
┌──────────────────────────────────────┐
│  🎯 Marathon Match Tournament 2026    │
│                                      │
│  Join our most prestigious challenge │
│  series. Win recognition and prizes! │
│                                      │
│        [Learn More >]                │
└──────────────────────────────────────┘
```

#### Challenge Header
- **Challenge Title** (H1, 32px)
- **Subtitle/Description** (16px, gray)
- **Challenge Type Badge** (e.g., "Development Challenge", "Marathon Match")
- **Quick Stats Row:**
  - Prize: $2,500
  - Duration: 4 weeks
  - Registrants: 42
  - Difficulty: Intermediate

#### Timeline Section
```
TIMELINE
━━━━━━━━━━━━━━━━━━
Registration     Jun 6 - Jun 20
Submission       Jun 21 - Jul 4
Review           Jul 5 - Jul 10
Results          Jul 11
```

#### Requirements Section
```
REQUIREMENTS
━━━━━━━━━━━━━━━━━━
Skills:
  • React.js
  • TypeScript
  • Node.js

Experience Level: Intermediate

Prerequisites:
  • Member in good standing
  • Minimum rating 1200
```

#### Prizes Section
```
PRIZES
━━━━━━━━━━━━━━━━━━
1st Place    $2,500 + 500 points
2nd Place    $1,500 + 300 points
3rd Place    $500 + 100 points
```

#### CTA Button
- **[REGISTER FOR CHALLENGE]** - Primary button (large, full width)
- Alternative states:
  - "ALREADY REGISTERED - VIEW DASHBOARD"
  - "REGISTRATION CLOSED"

#### Description/Specs
- Full problem statement
- Requirements
- Deliverables checklist

---

## SCREEN 4: Submission Upload (Desktop)

### Layout Structure
```
┌──────────────────────────────────────┐
│ Challenge: React Component Library   │
├──────────────────────────────────────┤
│                                      │
│ UPLOAD AREA (Center)                 │
│                                      │
│  📁 Drag files here or click         │
│                                      │
│     [CHOOSE FILES]                   │
│                                      │
│  Accepted: .zip, .rar, .7z           │
│  Max size: 100 MB                    │
│                                      │
├──────────────────────────────────────┤
│ FILES SELECTED (if any)              │
│ [File 1] ✓ 25.3 MB    [X]           │
│ [File 2] ✓ 5.1 MB     [X]           │
├──────────────────────────────────────┤
│ SUBMISSION DETAILS                   │
│                                      │
│ ☐ I agree to competition terms       │
│ ☐ I have tested on Windows/Mac/Linux │
│                                      │
│ [CANCEL]  [SUBMIT]                   │
└──────────────────────────────────────┘
```

### States to Design
1. **Empty State** - No files selected
2. **File Selected** - Show file(s) with size
3. **Uploading Progress** - Progress bar (0%, 50%, 100%)
4. **Validation Error** - "File format not supported" (red)
5. **Success State** - "✓ Submitted successfully! Submission ID: #12345"
6. **Upload Error** - "Upload failed. Try again or contact support."

### File Item Component
```
┌────────────────────────────────────────┐
│ 📦 solution.zip          ✓             │
│    25.3 MB                            │
│    [Remove]                           │
└────────────────────────────────────────┘
```

---

## SCREEN 5: Manage Submission (Desktop)

### Layout Structure
```
┌──────────────────────────────────────┐
│ Challenge: React Component Library   │
├──────────────────────────────────────┤
│                                      │
│ SUBMISSION STATUS                    │
│ Status: ✓ Under Review               │
│ Submitted: Jun 6, 2026 at 2:45 PM   │
│                                      │
│ Progress: Review in Progress (60%)   │
│ ████████░░░                          │
│                                      │
├──────────────────────────────────────┤
│ SUBMITTED FILES                      │
│ [Download All]                       │
│                                      │
│ 📦 solution.zip (25.3 MB)    [↓]    │
│ 📄 README.md (2.1 KB)        [↓]    │
│                                      │
├──────────────────────────────────────┤
│ SCORES (if review complete)          │
│ Code Quality:    85/100              │
│ Design:          92/100              │
│ Functionality:   88/100              │
│ Final Score:     88/100              │
│                                      │
│ [VIEW REVIEWER FEEDBACK]             │
│                                      │
├──────────────────────────────────────┤
│ ACTIONS                              │
│ [Download Submission Artifacts]      │
│ [Download Reviewer Info]             │
│ [Delete Submission]                  │
│ [View Submission History]            │
│                                      │
└──────────────────────────────────────┘
```

### Submission Status Examples
- ⚪ Submitted (Gray)
- 🟡 Under Review (Orange)
- ✓ Passed (Green)
- ✗ Failed (Red)
- ⏸ On Hold (Blue)

### Submission History Timeline
```
SUBMISSION HISTORY
━━━━━━━━━━━━━━━━━━
Jun 6, 2:45 PM   Submitted version 2
                 solution.zip (25.3 MB)
                 [Download]

Jun 5, 4:30 PM   Submitted version 1
                 solution.zip (24.8 MB)
                 [Download]
```

---

## SCREEN 6: Review Opportunity Details (Desktop)

### Layout Structure
```
┌──────────────────────────────────────┐
│ [← Back] Review Opportunity          │
├──────────────────────────────────────┤
│                                      │
│ OPPORTUNITY OVERVIEW                 │
│ Title: Review React Component Lib    │
│ Description: Help review submissions │
│                                      │
│ Status: Open                         │
│ Registrants: 8                       │
│                                      │
├──────────────────────────────────────┤
│ COMPENSATION                         │
│ Payment: $15-25 per submission       │
│ Estimated Earnings: $300-500         │
│ (based on 20-25 reviews)             │
│                                      │
├──────────────────────────────────────┤
│ TIMELINE                             │
│ Registration Opens: Jun 6            │
│ Registration Closes: Jun 13          │
│ Review Period: Jun 14 - Jul 4        │
│                                      │
├──────────────────────────────────────┤
│ ELIGIBILITY REQUIREMENTS             │
│ ✓ Member in good standing            │
│ ✓ Minimum rating: 1500               │
│ ✓ Experience with React              │
│ ✓ Previous review experience         │
│                                      │
│ Your Status: ✓ Eligible              │
│                                      │
├──────────────────────────────────────┤
│ REVIEW CRITERIA                      │
│ • Code Quality (40%)                 │
│ • Design Patterns (30%)              │
│ • Documentation (20%)                │
│ • Testing (10%)                      │
│                                      │
├──────────────────────────────────────┤
│ [APPLY AS REVIEWER]                  │
│ [VIEW CHALLENGE SPECS >]             │
│                                      │
└──────────────────────────────────────┘
```

---

## Component Library to Create

### Buttons
- **Primary:** Blue, full width or fixed width
- **Secondary:** Outline blue
- **Tertiary:** Ghost/text button
- **Danger:** Red background
- **Disabled state:** Gray, no pointer

### Cards
- **Elevation:** Material shadow (1, 4, 8)
- **Padding:** 16px, 24px options
- **Hover state:** Slight shadow increase
- **Border radius:** 8px

### Badges/Chips
- **Success:** Green background, white text
- **Warning:** Orange background
- **Error:** Red background
- **Info:** Blue background
- **Neutral:** Gray background

### Input Fields
- **Text input:** Border, padding, focus state (blue border)
- **Search field:** Icon, placeholder, clear button
- **Dropdown:** Select, options list, arrow icon
- **Checkbox:** Checked/unchecked states
- **Radio:** Selected/unselected states

### Tabs
- **Active:** Blue underline, blue text
- **Inactive:** Gray text
- **Hover:** Light gray background

### Modal/Dialog
- **Background:** Overlay (semi-transparent black)
- **Content:** White card, centered
- **Close button:** X icon (top right)

---

## Design Specifications

### Responsive Breakpoints
- Desktop: 1680px (content: 1200px)
- Mobile: 393px (iPhone 16)

### Spacing Scale (8px grid)
- xs: 4px
- sm: 8px
- md: 16px
- lg: 24px
- xl: 32px
- 2xl: 48px

### Typography Scale
- h1: 48px, bold, Figtree
- h2: 32px, bold, Figtree
- h3: 24px, medium, Figtree
- h4: 20px, medium, Figtree
- body-large: 18px, regular, Nunito Sans
- body: 16px, regular, Nunito Sans
- body-small: 14px, regular, Nunito Sans
- caption: 12px, regular, Nunito Sans

### Elevation/Shadows
- elevation-0: none
- elevation-1: 0 1px 3px rgba(0,0,0,0.12)
- elevation-4: 0 4px 6px rgba(0,0,0,0.16)
- elevation-8: 0 8px 16px rgba(0,0,0,0.20)

---

## Design Checklist

### For Each Screen:
- [ ] Mobile version designed (393px width)
- [ ] Desktop version designed (1200px content width)
- [ ] All states shown (empty, loading, error, success)
- [ ] Icons added (Material Design only)
- [ ] Colors from palette applied
- [ ] Typography following scale
- [ ] Spacing consistent with 8px grid
- [ ] Component instances used (not copied)
- [ ] Naming conventions followed
- [ ] Interactions documented

### Before Export:
- [ ] All text content finalized
- [ ] No placeholder text remaining
- [ ] All images/icons properly sized
- [ ] Colors verified for contrast (AA standard)
- [ ] Responsive behavior clear
- [ ] Component library clean and organized
