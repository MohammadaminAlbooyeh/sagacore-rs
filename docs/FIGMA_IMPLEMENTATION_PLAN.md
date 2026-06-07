# Figma Implementation Plan

## Figma File Setup

### File Name
**TC OPP - 06 - Design** (Sharable link needed for submission)

### Page Structure
```
1. 🎯 COVER PAGE
   - Project title
   - Design system overview
   - Key screens preview

2. 🧩 COMPONENTS
   - Color Variables / Styles
   - Typography / Text Styles
   - Button Components
   - Card Components
   - Badge / Chip Components
   - Form Input Components
   - Modal / Dialog Components
   - Navigation Components

3. 📐 GUIDES & SPECS
   - Spacing grid (8px)
   - Responsive breakpoints
   - Shadow definitions
   - Icon usage guide

4. 🖥️ DESKTOP - Opportunities List
   - Main screen (1200px content)
   - Filter panel (240px)
   - Empty state
   - No results state
   - Loading state (optional)

5. 🖥️ DESKTOP - Challenge Details
   - Main screen
   - Sidebar navigation highlighted
   - All tabs content areas
   - CTA variations

6. 🖥️ DESKTOP - Upload Submission
   - Empty state
   - File selected state
   - Progress state
   - Success state
   - Error state

7. 🖥️ DESKTOP - Manage Submission
   - Status overview
   - Files section
   - Scores section (if complete)
   - Actions section
   - History timeline

8. 🖥️ DESKTOP - Review Opportunity Details
   - Overview section
   - Compensation section
   - Timeline section
   - Requirements section
   - CTA section

9. 📱 MOBILE - Opportunities List
   - Mobile layout (393px)
   - Filter bottom sheet
   - Card layout (single column)
   - Mobile empty state

10. 📱 MOBILE - [Other screens as time allows]
    - Challenge Details (mobile version)
    - [Additional mobile screens]

11. 🔄 INTERACTIONS & NOTES
    - Hover states
    - Click states
    - Transitions
    - Responsive behavior
    - Special notes
```

---

## Step-by-Step Implementation

### Step 1: Initialize Figma (15 minutes)
```
1. Create new Figma file: "TC OPP - 06 - Design"
2. Set up pages (above structure)
3. Add cover page with project info
4. Share link & bookmark
```

### Step 2: Design System Foundation (45 minutes)

#### Color Palette
```
Create Figma library components for:
- Primary Blue (#1976D2)
- Secondary Teal (#00897B)
- Success Green (#388E3C)
- Error Red (#D32F2F)
- Warning Orange (#F57C00)
- Info Cyan (#0288D1)
- Gray 50 - Gray 900 (8 grays)

Create Color Variables (Figma Variables):
- Colors/Primary
- Colors/Secondary
- Colors/Success
- Colors/Neutral
- etc.
```

#### Typography Styles
```
Create Text Styles in Figma:
- Heading/H1 (48px, Figtree, Bold)
- Heading/H2 (32px, Figtree, Bold)
- Heading/H3 (24px, Figtree, Medium)
- Heading/H4 (20px, Figtree, Medium)
- Body/Large (18px, Nunito Sans, Regular)
- Body/Regular (16px, Nunito Sans, Regular)
- Body/Small (14px, Nunito Sans, Regular)
- Caption (12px, Nunito Sans, Regular)

Note: Apply line heights (1.3 for headings, 1.5 for body)
```

#### Grid Setup
```
Create master components or guides for:
- 8px spacing grid
- Responsive grid (1200px content width)
- Column layouts (12-column grid ideal)
```

### Step 3: Component Library (1.5 hours)

#### Button Components
```
Button / Primary / Default
├── Variants:
│   ├── Size: Small (32px h), Medium (40px h), Large (48px h)
│   ├── State: Default, Hover, Active, Disabled
│   └── Width: Fixed (auto), Full width
├── Properties:
│   ├── Label: "Button text"
│   ├── Icon: None / Left / Right
│   └── Loading: False / True

Button / Secondary (same structure)
Button / Tertiary (same structure)
Button / Danger (same structure)
```

#### Card Components
```
Card / Opportunity
├── Content:
│   ├── Header (type badge + favorite button)
│   ├── Title (truncated)
│   ├── Subtitle (track/category)
│   ├── Stats (prize, time, registrants)
│   ├── Tags
│   └── CTA button
├── Variants:
│   ├── Elevation: 1, 4, 8
│   └── State: Default, Hover
├── Size: Fixed (320px width recommended)

Card / Generic
├── Padding: 16px, 24px
├── Variants by elevation
```

#### Badge Components
```
Badge / Status
├── Variants:
│   ├── Active (green)
│   ├── Past (gray)
│   ├── Registering (blue)
│   ├── In Progress (orange)
│   ├── Closed (red)
│   ├── Error (red)
│   ├── Success (green)
│   ├── Warning (orange)
│   └── Info (blue)

Badge / Type
├── Challenge (blue)
├── Engagement (orange)
├── Review (purple)
├── Copilot (teal)

Chip / Tag
├── Filled variant
├── Outline variant
├── With close button (optional)
```

#### Input Components
```
Input / Text
├── Variants:
│   ├── Default, Focused, Error, Disabled
│   └── With label / Without label
├── Includes: Placeholder, error message, helper text

Input / Search
├── Icon: Search icon (left)
├── Clear button (right, on input)

Select / Dropdown
├── Default state, Open state, Error
├── Options list below

Checkbox
├── Unchecked, Checked, Indeterminate, Disabled

Radio
├── Unselected, Selected, Disabled
```

#### Navigation Components
```
Tabs / Segmented Control
├── Variants:
│   ├── Default, Hover, Active, Disabled
│   └── Icon only / Label only / Icon + Label
├── Horizontal scroll for mobile

Tabs / Top Navigation
├── Similar structure for top nav bar

Breadcrumbs
├── Separator: "/"
├── Last item not clickable
```

### Step 4: Desktop Screens - Opportunities List (2 hours)

#### Layout
```
Frame: "Opportunities List / Default State" (1200px wide)
├── Header
│   ├── Topcoder Logo (left)
│   ├── "Opportunities" H1 heading (center-left)
│   └── Search bar (right, 300px wide)
├── Main Content (flex layout, horizontal)
│   ├── Filter Sidebar (240px, sticky)
│   │   ├── "FILTERS" heading
│   │   ├── Filter sections (checkboxes)
│   │   └── [Clear Filters] button
│   └── Content Area (auto width)
│       ├── Tabs / Segmented Control
│       ├── Sort Dropdown (right-aligned)
│       ├── Grid of Opportunity Cards (2-3 per row)
│       │   └── Cards using component instances
│       └── Pagination
```

#### Variants to Create
1. **Default State** - All cards shown, filters default
2. **Empty State** - No opportunities (filters applied)
3. **No Results State** - Search returned nothing
4. **Loading State** - Card skeletons
5. **Filter Sidebar Collapsed** (mobile prep)

#### Card Content Example
```
Challenge Title
Competition • Development

🏆 Prize: $2,500
📅 Ends in: 3 days
👥 Registrants: 42
🎯 Difficulty: Intermediate

[React] [TypeScript] [Node.js]

[LEARN MORE >]
```

### Step 5: Desktop Screens - Challenge Details (1.5 hours)

#### Layout
```
Frame: "Challenge Details / Details Tab" (1200px wide)
├── Header
│   ├── [← Back] link
│   └── Challenge Title
├── Main Content (2 columns)
│   ├── Left Sidebar (400px, sticky)
│   │   ├── "CHALLENGE TABS" heading
│   │   ├── Tab items (Details, Registrants, Submissions, etc.)
│   │   └── Details tab highlighted
│   └── Right Column (scrollable)
│       ├── Program Banner (if applicable)
│       ├── Challenge Header
│       │   ├── Title (H2)
│       │   ├── Subtitle
│       │   ├── Type badge
│       │   └── Quick stats row
│       ├── Timeline section
│       ├── Requirements section
│       ├── Prizes section
│       ├── [REGISTER FOR CHALLENGE] button
│       └── Full description (scrolls)
```

### Step 6: Desktop Screens - Upload & Manage (3 hours)

#### Upload Submission
```
Frame: "Upload Submission / Empty State" (800px centered)
├── Challenge title bar
├── Upload Area
│   ├── 📁 icon
│   ├── "Drag files here or click" text
│   ├── [CHOOSE FILES] button
│   └── Format/size info
├── Files section (if files selected)
│   └── File items with remove option
└── Terms + [SUBMIT] button

Variants:
- Empty state
- File selected
- Uploading (progress bar)
- Success
- Error
```

#### Manage Submission
```
Frame: "Manage Submission / Default" (1200px)
├── Challenge title bar
├── Status section
│   ├── Status badge
│   ├── Submitted date/time
│   └── Progress bar
├── Files section
│   ├── [Download All] button
│   └── File items with download icons
├── Scores section (if complete)
│   ├── Score items
│   └── [VIEW FEEDBACK] button
└── Actions section
    └── Action buttons (download, delete, history)
```

### Step 7: Desktop Screens - Review Opportunity (1.5 hours)

#### Layout
```
Frame: "Review Opportunity / Default" (1000px centered)
├── Header
│   ├── [← Back] link
│   └── "Review Opportunity" heading
├── Opportunity Overview section
│   ├── Title (H2)
│   ├── Description
│   ├── Status badge
│   └── Registrants count
├── Compensation section
│   ├── Payment range
│   └── Estimated earnings
├── Timeline section
├── Eligibility section
│   ├── Requirements checklist
│   └── "Your Status" badge
├── Review Criteria section
│   └── Criteria list with percentages
└── Action buttons
    ├── [APPLY AS REVIEWER]
    └── [VIEW CHALLENGE SPECS >]
```

### Step 8: Mobile Screens - Opportunities List (1.5 hours)

#### Layout Changes
```
Frame: "Opportunities List / Mobile / Default" (393px wide)
├── Header
│   ├── Logo (left)
│   ├── Menu icon (right)
│   └── [Search underneath, full width]
├── Filter Toggle
│   └── [⬆ Show Filters] or [⬇ Hide Filters]
├── Tabs (horizontal scroll)
├── Sort dropdown
├── Cards (single column, full width)
└── Pagination (simplified)

Key Differences:
- Filter sidebar becomes bottom sheet (tap to expand)
- Reduced margin/padding (16px instead of 24px)
- Single column card layout
- Simplified spacing
```

---

## Component Implementation Checklist

### Buttons
- [ ] Primary (all sizes, states)
- [ ] Secondary (all sizes, states)
- [ ] Tertiary (all sizes, states)
- [ ] Danger (all sizes, states)
- [ ] Icon buttons

### Cards
- [ ] Opportunity card
- [ ] Generic card
- [ ] Card with different elevations

### Forms
- [ ] Text input
- [ ] Search input
- [ ] Select/dropdown
- [ ] Checkbox
- [ ] Radio buttons

### Navigation
- [ ] Tabs/segmented control
- [ ] Sidebar navigation
- [ ] Breadcrumbs

### Feedback
- [ ] Badges (all types)
- [ ] Chips/tags
- [ ] Progress bar
- [ ] Loading skeleton

### Layout
- [ ] Grid layouts
- [ ] Sidebar layouts
- [ ] Modal overlay

---

## Timeline

| Phase | Duration | Deadline |
|-------|----------|----------|
| Setup + Components | 2-3 hours | Today (Jun 7) |
| Desktop Screens | 4-5 hours | Jun 7-8 |
| Mobile Screens | 1.5-2 hours | Jun 8 |
| Polish + Export | 1-2 hours | Jun 8-9 |
| **Total** | **10-12 hours** | **Jun 9** |

---

## Next Steps

1. **Open Figma** → Create new file
2. **Import fonts** → Figtree & Nunito Sans
3. **Create colors** → From design-system-resources.md
4. **Build components** → Start with buttons, cards, badges
5. **Design screens** → Follow order (Opportunities → Details → Forms)
6. **Export & Test** → Marvel preview + PNG exports
7. **Submit** → Follow submission requirements

---

## Important Reminders

✅ **Use Component Instances** - Don't copy/paste, use instances
✅ **Follow Naming** - Consistent naming for easy organization
✅ **Material Icons Only** - No custom icons
✅ **Figtree + Nunito Sans** - Only these two fonts
✅ **8px Grid** - All spacing multiples of 8px
✅ **No Stock Photos** - Original design only
✅ **Responsive** - Test at 1200px (desktop) and 393px (mobile)

---

## Figma Tips for This Project

1. **Create a "Component Playground" frame** - Test all component states before using in screens
2. **Use Auto Layout** - For cards, buttons, form inputs (easier to update)
3. **Create a "Spacing Reference"** - Show 8px, 16px, 24px, 32px, 48px spacing
4. **Document on each page** - Add text notes explaining what's shown
5. **Use Color Variables** - When Figma Variables available (easier updates)
6. **Frame naming consistency** - [Page] / [State] / [Variant]
7. **Group by functionality** - Keep related items organized in folder structure
