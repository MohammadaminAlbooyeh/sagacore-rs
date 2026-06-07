# Step-by-Step Figma Setup & Design Guide

**Time to complete:** 30 minutes setup + start designing

---

## PART 1: FIGMA FILE SETUP (5 minutes)

### Step 1.1: Create New File
1. Go to `figma.com`
2. Click **"New file"**
3. Name it: `Topcoder Opportunities Design`
4. Click **"Create"**

### Step 1.2: Create Pages Structure
Right-click on "Page 1" and organize pages like this:

```
Topcoder Opportunities Design
├── 00_START_HERE (keep as default page, add notes)
├── 01_Design_System
│   ├── Colors
│   ├── Typography
│   └── Components
├── 02_Desktop_Screens
│   ├── 1_Opportunities_Listing
│   ├── 2_Challenge_Details
│   ├── 3_Submission_Upload
│   ├── 4_Manage_Submission
│   └── 5_Review_Opportunity
├── 03_Mobile_Screens
│   └── 1_Opportunities_Listing_Mobile
└── 04_Archive (for old versions)
```

**How to create pages:**
- Right-click "Page 1" → "Rename" → type new name
- Right-click in sidebar → "New page"
- Drag pages to organize (if Figma supports it)

---

## PART 2: SET UP COLORS (10 minutes)

### Step 2.1: Go to Colors Page
1. Click on **"01_Design_System"** → **"Colors"** page
2. Create a simple color reference layout

### Step 2.2: Add Color Tiles
For each color below, create a rectangle (200px x 100px):

**Primary Colors:**
1. Create rectangle, fill: `#1976D2` (Primary Blue)
   - Add text label: "Primary Blue #1976D2"
2. Create rectangle, fill: `#00897B` (Secondary Teal)
   - Add text label: "Secondary Teal #00897B"
3. Create rectangle, fill: `#388E3C` (Success Green)
   - Add text label: "Success Green #388E3C"
4. Create rectangle, fill: `#D32F2F` (Error Red)
   - Add text label: "Error Red #D32F2F"
5. Create rectangle, fill: `#F57C00` (Warning Orange)
   - Add text label: "Warning Orange #F57C00"
6. Create rectangle, fill: `#0288D1` (Info Blue)
   - Add text label: "Info Blue #0288D1"

**Neutral Colors:**
7. Create rectangle, fill: `#212121` (Gray 900)
8. Create rectangle, fill: `#616161` (Gray 700)
9. Create rectangle, fill: `#9E9E9E` (Gray 500)
10. Create rectangle, fill: `#E0E0E0` (Gray 300)
11. Create rectangle, fill: `#F5F5F5` (Gray 100)
12. Create rectangle, fill: `#FAFAFA` (Gray 50)

**Arrange them:**
- Create 2 rows: 6 colors each
- Space them 16px apart
- Add labels below each

### Step 2.3: Create Color Styles (Optional but Recommended)
1. Select the Primary Blue rectangle
2. Right-click → **"Create color style"**
3. Name it: `Color / Primary Blue`
4. Repeat for all 12 colors

This way you can reuse colors across your design.

---

## PART 3: SET UP TYPOGRAPHY (5 minutes)

### Step 3.1: Go to Typography Page
1. Click **"Typography"** page in "01_Design_System"

### Step 3.2: Create Type Scale Reference
Create text elements with these specs:

**Headings (Use Figtree font):**
```
H1: 48px, Bold, Figtree
H2: 32px, Bold, Figtree
H3: 24px, Medium, Figtree
H4: 20px, Medium, Figtree
```

**Body Text (Use Nunito Sans):**
```
Body Large: 18px, Regular, Nunito Sans
Body: 16px, Regular, Nunito Sans
Body Small: 14px, Regular, Nunito Sans
Caption: 12px, Regular, Nunito Sans
```

**Example layout:**
```
H1: This is a Heading 1 - 48px Bold Figtree
H2: This is a Heading 2 - 32px Bold Figtree
H3: This is a Heading 3 - 24px Medium Figtree
H4: This is a Heading 4 - 20px Medium Figtree

Body Large: This is body large text - 18px Regular Nunito Sans
Body: This is body text - 16px Regular Nunito Sans
Body Small: This is small body text - 14px Regular Nunito Sans
Caption: This is caption text - 12px Regular Nunito Sans
```

### Step 3.3: Create Text Styles (Optional)
1. Select "H1" text
2. Right-click → **"Create text style"**
3. Name it: `Typography / H1`
4. Repeat for all text sizes

---

## PART 4: CREATE COMPONENTS (15 minutes)

### Step 4.1: Go to Components Page
1. Click **"Components"** page in "01_Design_System"

### Step 4.2: Create Button Component

**Primary Button:**
1. Create rectangle: `120px width, 40px height`
2. Fill: `#1976D2` (Primary Blue)
3. Border radius: `4px`
4. Add text: "Button" (white, center, Nunito Sans 14px Medium)
5. Group rectangle + text together
6. Right-click group → **"Create component"**
7. Name it: `Button / Primary`

**Secondary Button:**
1. Create rectangle: `120px width, 40px height`
2. Fill: none (transparent)
3. Border: `2px solid #1976D2`
4. Border radius: `4px`
5. Add text: "Button" (blue, center)
6. Group and create component
7. Name it: `Button / Secondary`

### Step 4.3: Create Card Component
1. Create rectangle: `300px width, 200px height`
2. Fill: `#FFFFFF` (white)
3. Border radius: `8px`
4. Add shadow: `Material elevation-4` (approximate: 0 4px 6px rgba(0,0,0,0.16))
5. Add padding: 16px inside
6. Group elements
7. Create component
8. Name it: `Card / Base`

### Step 4.4: Create Badge Component
1. Create rounded rectangle: `80px width, 24px height`
2. Border radius: `12px` (pill shape)
3. Fill: `#388E3C` (Success Green)
4. Add text: "Active" (white, center, Nunito Sans 12px)
5. Group and create component
6. Name it: `Badge / Success`

**Create other badge variants:**
- `Badge / Warning` (fill: #F57C00)
- `Badge / Error` (fill: #D32F2F)
- `Badge / Info` (fill: #0288D1)

### Step 4.5: Create Tab Component
1. Create rectangle: `100px width, 40px height`
2. Fill: transparent or light gray
3. Add text: "Tab" (center)
4. Add bottom border: `3px solid #1976D2` (for active state)
5. Create component
6. Name it: `Tab / Active`

**Create inactive variant:**
- Same but no blue border, gray text

---

## PART 5: START DESIGNING SCREEN 1 (10 minutes setup)

### Step 5.1: Go to Desktop Screens Page
1. Click **"02_Desktop_Screens"** → **"1_Opportunities_Listing"**

### Step 5.2: Set Up Artboard/Frame
1. Create new **Frame**: 
   - Width: `1680px`
   - Height: `2000px` (start with this, expand as needed)
   - Name it: `Opportunities Listing - Desktop`

### Step 5.3: Create Layout Structure
Inside the frame, create 3 sections:

**Section 1: Header (0-80px height)**
```
Create a rectangle background: 1680px x 80px
Fill: #FFFFFF with bottom border: 1px solid #E0E0E0

Inside add:
- Topcoder logo (left, 16px margin)
- "Opportunities" heading (16px from logo)
- Search bar (right side, 24px margin)
```

**Section 2: Main Content (80px - end)**
Create another rectangle or use layout grid:
```
Left Panel (80-320px):
  - Width: 240px
  - Background: #FAFAFA
  - Add FILTERS heading (16px from top, bold)
  - Add filter sections below (see design brief)

Main Area (320px - 1680px):
  - Tabs at top (16px padding)
  - Sort dropdown (16px from tabs)
  - Opportunity cards in grid (3 columns for desktop)
  - Padding: 24px
```

### Step 5.4: Add Filters to Left Panel
Create text + checkboxes:
```
OPPORTUNITY TYPE
☐ Challenges
☐ Engagements
☐ Review Opportunities
☐ Copilot Opportunities

TRACK
☐ Development
☐ Design
☐ Data Science
☐ AI
☐ QA

STATUS
☐ Active
☐ Past

PRIZE RANGE
☐ $0-$500
☐ $500-$2,500
☐ $2,500+

DURATION
☐ < 1 week
☐ 1-4 weeks
☐ > 4 weeks
```

(Use rectangles for checkboxes, text for labels)

### Step 5.5: Add Tabs/Segmented Control
Create 5 tabs at top of main area:
```
[All] [Challenges] [Engagements] [Review Opp] [Copilot Opp]
```

Make first tab look "active" (blue, bold)

### Step 5.6: Add Sort Dropdown
Create dropdown button right of tabs:
```
"Sort By: Most Recent" ↓
```

### Step 5.7: Create One Opportunity Card
Using the Card component you created, design a full opportunity card:

```
┌─────────────────────────────────┐
│ 🎯 [Status: Active] ♡           │  ← Icon, badge, heart icon
├─────────────────────────────────┤
│ React Component Library          │  ← Title (16px, bold)
│ Development Challenge            │  ← Subtitle (14px, gray)
├─────────────────────────────────┤
│ 🏆 Prize: $2,500                │  ← Icon + text
│ 📅 Ends in: 3 days              │
│ 👥 Registrants: 42              │
│ 🎯 Difficulty: Intermediate     │
├─────────────────────────────────┤
│ [development] [react] [node.js] │  ← Tag chips
├─────────────────────────────────┤
│         [LEARN MORE >]           │  ← Button
└─────────────────────────────────┘
```

**Steps:**
1. Start with Card component
2. Add icon at top-left (use Material Design icon - e.g., target icon)
3. Add badge (use Badge component) - "Active"
4. Add heart icon (top-right)
5. Add title text (16px bold, Figtree)
6. Add subtitle (14px gray)
7. Add 4 lines with icons + text (14px)
8. Add 3 tag chips (use Badge component)
9. Add "Learn More" button at bottom

### Step 5.8: Duplicate Card for Grid
1. Select the card you created
2. Press **Ctrl+D** (or Cmd+D) to duplicate
3. Duplicate it 5-6 times to create a grid
4. Arrange them in 3 columns, 2 rows
5. Space them 16px apart

---

## PART 6: ADD EMPTY STATE & NO RESULTS

### Step 6.1: Create Empty State Screen
1. Create new frame below your main screen
2. Name it: `Opportunities Listing - Empty State`
3. Same layout structure
4. Instead of cards, add:

```
┌──────────────────────────────────┐
│                                  │
│        🔍 No opportunities       │
│                                  │
│  Try adjusting your filters or   │
│  check back later                │
│                                  │
│      [Clear Filters]             │
│                                  │
└──────────────────────────────────┘
```

### Step 6.2: Create No Results State
1. Create new frame
2. Name it: `Opportunities Listing - No Results`
3. Add:

```
┌──────────────────────────────────┐
│                                  │
│  😅 No matches found            │
│                                  │
│  We couldn't find opportunities  │
│  matching "AI React"             │
│                                  │
│  Try other keywords or filters   │
│                                  │
└──────────────────────────────────┘
```

---

## PART 7: MOBILE VERSION (Quick)

### Step 7.1: Go to Mobile Screens Page
1. Click **"03_Mobile_Screens"** → **"1_Opportunities_Listing_Mobile"**

### Step 7.2: Create Mobile Frame
1. New frame:
   - Width: `393px`
   - Height: `2000px`
   - Name: `Opportunities Listing - Mobile`

### Step 7.3: Mobile Layout Differences
Keep the same structure but:
- Filter panel: **Collapsed by default**, tap to expand as bottom sheet
- Tabs: Horizontal scroll if needed
- Cards: **Full width, single column** (1 card per row)
- Smaller margins (16px instead of 24px)

**Quick copy from desktop:**
1. Select all desktop elements
2. Copy (Ctrl+C)
3. Paste on mobile page (Ctrl+V)
4. Adjust widths and heights for mobile
5. Remove 3-column grid, make 1 column

---

## CHECKLIST: Before Moving to Next Screen

✅ Figma file created and organized
✅ Colors added to palette
✅ Typography reference created
✅ Components created (Button, Card, Badge, Tab)
✅ Desktop opportunities listing designed
✅ Mobile opportunities listing designed
✅ Empty state designed
✅ No results state designed
✅ All text is placeholder-friendly (can be changed later)

---

## NEXT STEPS

Once you complete Screen 1:
1. **Share Figma link** with me
2. I'll review and give feedback
3. Make quick adjustments
4. Move to Screen 2 (Challenge Details)

---

## TIPS WHILE DESIGNING

✅ **Use keyboard shortcuts:**
   - `Ctrl+D` (Cmd+D on Mac) = Duplicate
   - `Ctrl+G` (Cmd+G) = Group
   - `Ctrl+K` (Cmd+K) = Create component
   - Hold `Shift` = Resize proportionally

✅ **Keep it organized:**
   - Group related elements
   - Name layers clearly
   - Use folders for component variants

✅ **Use alignment tools:**
   - Right panel has "Align" options
   - Use `Space` to auto-distribute elements

✅ **Reference the design brief:**
   - Open `/docs/design-brief.md`
   - It has all the specifications

❌ **Don't overthink:**
   - Simple & clean layout wins
   - Perfect pixels matter less than good hierarchy
   - You can refine later

---

## TIME ESTIMATE

- Setup (colors, typography, components): **20 minutes**
- Screen 1 desktop: **45 minutes**
- Screen 1 mobile: **30 minutes**
- Empty + No results states: **15 minutes**

**Total for Screen 1: ~2 hours**

---

**Ready? Open Figma now and follow these steps!** 🚀

When done, send me the Figma link and I'll review.
