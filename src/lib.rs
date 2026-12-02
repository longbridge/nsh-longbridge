//! nsh-longbridge: Longbridge's shared NSH component library. A quiet,
//! neutral look (the `neutral` palette by default) on `nsh/base`'s
//! behavior, one Rust implementation for TSX apps (`import { Button } from
//! "nsh-longbridge"`) and Rust apps (`use nsh_longbridge::button`).
//!
//! - [`theme`]: tokens in three layers (seeds, semantic, per component),
//!   how a read resolves (a scope, the app's tokens, the derived
//!   default), and the registry `themes/default.json` is made of.
//! - [`foundation`]: `Size`, control heights and hit slop, text sizes and
//!   line heights, focus ring, press feedback, motion, shadows, icons, the
//!   field look, the library's own words.
//! - [`components`]: one file per component.
//!
//! Contracts: `docs/tokens.md`, `docs/conventions.md`,
//! `docs/components/<component>.md`.

pub mod components;
pub mod foundation;
pub mod theme;

use nsh_core::prelude::*;

/// `chrono`, the dates of `Calendar` and `DatePicker`: the version
/// `nsh/base` uses, so an app builds its dates with the same crate.
pub use chrono;

pub use crate::{
    components::{
        alert::{
            Alert, AlertAction, AlertActionElement, AlertActionProps, AlertDescription,
            AlertDescriptionElement, AlertDescriptionProps, AlertElement, AlertProps, AlertTitle,
            AlertTitleElement, AlertTitleProps, AlertVariant, alert, alert_action,
            alert_description, alert_title,
        },
        alert_dialog::{
            AlertDialog, AlertDialogAction, AlertDialogActionElement, AlertDialogCancel,
            AlertDialogCancelElement, AlertDialogContent, AlertDialogContentElement,
            AlertDialogContentProps, AlertDialogDescription, AlertDialogDescriptionElement,
            AlertDialogDescriptionProps, AlertDialogElement, AlertDialogEvent, AlertDialogFooter,
            AlertDialogFooterElement, AlertDialogFooterProps, AlertDialogHeader,
            AlertDialogHeaderElement, AlertDialogHeaderProps, AlertDialogMedia,
            AlertDialogMediaElement, AlertDialogMediaProps, AlertDialogProps, AlertDialogTitle,
            AlertDialogTitleElement, AlertDialogTitleProps, alert_dialog, alert_dialog_action,
            alert_dialog_cancel, alert_dialog_content, alert_dialog_description,
            alert_dialog_footer, alert_dialog_header, alert_dialog_media, alert_dialog_title,
        },
        avatar::{
            Avatar, AvatarBadge, AvatarBadgeElement, AvatarBadgeProps, AvatarElement, AvatarEvent,
            AvatarGroup, AvatarGroupCount, AvatarGroupCountElement, AvatarGroupElement,
            AvatarGroupProps, AvatarProps, AvatarStatus, avatar, avatar_badge, avatar_group,
            avatar_group_count,
        },
        badge::{Badge, BadgeElement, BadgeProps, BadgeVariant, badge},
        button::{Button, ButtonElement, ButtonEvent, ButtonProps, ButtonVariant, button},
        calendar::{
            Calendar, CalendarElement, CalendarEntry, CalendarEvent, CalendarItemKind,
            CalendarProps, CalendarValue, Date, Matcher, YearRange, calendar,
        },
        card::{
            Card, CardAction, CardActionElement, CardActionProps, CardContent, CardContentElement,
            CardContentProps, CardDescription, CardDescriptionElement, CardDescriptionProps,
            CardElement, CardFooter, CardFooterElement, CardFooterProps, CardHeader,
            CardHeaderElement, CardHeaderProps, CardProps, CardTitle, CardTitleElement,
            CardTitleProps, card, card_action, card_content, card_description, card_footer,
            card_header, card_title,
        },
        checkbox::{
            Checkbox, CheckboxApi, CheckboxElement, CheckboxEvent, CheckboxProps, checkbox,
        },
        combobox::{Combobox, ComboboxElement, ComboboxEvent, ComboboxProps, combobox},
        command::{
            Command, CommandApi, CommandDialog, CommandDialogElement, CommandDialogProps,
            CommandElement, CommandEntry, CommandEvent, CommandItem, CommandProps, command,
            command_dialog,
        },
        context_menu::{
            ContextMenu, ContextMenuElement, ContextMenuEvents, ContextMenuProps, context_menu,
        },
        data_table::{
            DataTable, DataTableAlign, DataTableApi, DataTableCell, DataTableCellClass,
            DataTableCellPosition, DataTableCellRange, DataTableClasses, DataTableColumn,
            DataTableColumnGroup, DataTableColumnMove, DataTableColumnPress, DataTableContextMenu,
            DataTableDump, DataTableElement, DataTableEvent, DataTableHeaderCell, DataTablePress,
            DataTableProps, DataTableRange, DataTableRows, DataTableSelection, DataTableSort,
            DataTableSortDirection, DataTableStyles, DataTableTarget, data_table,
        },
        date_picker::{
            DatePicker, DatePickerApi, DatePickerElement, DatePickerEvent, DatePickerProps,
            DatePickerValue, DateRangePreset, DateTime, HourCycle, PickedDate, TimeOfDay,
            TimePrecision, date_picker,
        },
        dialog::{
            Dialog, DialogClose, DialogCloseElement, DialogCloseProps, DialogContent,
            DialogContentElement, DialogContentProps, DialogDescription, DialogDescriptionElement,
            DialogDescriptionProps, DialogElement, DialogEvent, DialogFooter, DialogFooterElement,
            DialogFooterProps, DialogHeader, DialogHeaderElement, DialogHeaderProps,
            DialogPlacement, DialogProps, DialogTitle, DialogTitleElement, DialogTitleProps,
            dialog, dialog_close, dialog_content, dialog_description, dialog_footer, dialog_header,
            dialog_title,
        },
        dropdown_menu::{
            DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuCheckboxItemElement,
            DropdownMenuCheckboxItemEvent, DropdownMenuCheckboxItemProps, DropdownMenuElement,
            DropdownMenuEvent, DropdownMenuGroup, DropdownMenuGroupElement, DropdownMenuGroupProps,
            DropdownMenuItem, DropdownMenuItemElement, DropdownMenuItemEvent,
            DropdownMenuItemProps, DropdownMenuLabel, DropdownMenuLabelElement,
            DropdownMenuLabelProps, DropdownMenuProps, DropdownMenuRadioGroup,
            DropdownMenuRadioGroupElement, DropdownMenuRadioGroupEvent,
            DropdownMenuRadioGroupProps, DropdownMenuRadioItem, DropdownMenuRadioItemElement,
            DropdownMenuRadioItemProps, DropdownMenuSeparator, DropdownMenuSeparatorElement,
            DropdownMenuSeparatorProps, DropdownMenuShortcut, DropdownMenuShortcutElement,
            DropdownMenuShortcutProps, DropdownMenuSub, DropdownMenuSubElement,
            DropdownMenuSubEvent, DropdownMenuSubProps, DropdownMenuSubTrigger,
            DropdownMenuSubTriggerElement, DropdownMenuSubTriggerProps, MenuItemVariant,
            dropdown_menu, dropdown_menu_checkbox_item, dropdown_menu_group, dropdown_menu_item,
            dropdown_menu_label, dropdown_menu_radio_group, dropdown_menu_radio_item,
            dropdown_menu_separator, dropdown_menu_shortcut, dropdown_menu_sub,
            dropdown_menu_sub_trigger,
        },
        field::{
            Field, FieldContent, FieldContentElement, FieldContentProps, FieldDescription,
            FieldDescriptionElement, FieldDescriptionProps, FieldElement, FieldError,
            FieldErrorElement, FieldErrorMessage, FieldErrorProps, FieldErrors, FieldGroup,
            FieldGroupElement, FieldGroupProps, FieldLabel, FieldLabelElement, FieldLabelProps,
            FieldLegend, FieldLegendElement, FieldLegendProps, FieldLegendVariant,
            FieldOrientation, FieldProps, FieldSeparator, FieldSeparatorElement,
            FieldSeparatorProps, FieldSet, FieldSetElement, FieldSetProps, FieldTitle,
            FieldTitleElement, FieldTitleProps, field, field_content, field_description,
            field_error, field_group, field_label, field_legend, field_separator, field_set,
            field_title,
        },
        input::{
            AutoComplete, Input, InputApi, InputCaretEvent, InputElement, InputEvent,
            InputPasteEvent, InputPastedFile, InputProps, InputUnreadFile, InputVariant, input,
        },
        input_group::{
            InputGroup, InputGroupAddon, InputGroupAddonElement, InputGroupAddonProps,
            InputGroupAlign, InputGroupButton, InputGroupButtonElement, InputGroupButtonEvent,
            InputGroupButtonProps, InputGroupElement, InputGroupPasswordToggle,
            InputGroupPasswordToggleElement, InputGroupPasswordToggleEvent,
            InputGroupPasswordToggleProps, InputGroupProps, input_group, input_group_addon,
            input_group_button, input_group_password_toggle,
        },
        kbd::{
            Kbd, KbdElement, KbdGroup, KbdGroupElement, KbdGroupProps, KbdProps, kbd, kbd_group,
        },
        label::{Label, LabelElement, LabelProps, label},
        pagination::{
            Pagination, PaginationElement, PaginationEvent, PaginationItemKind,
            PaginationItemState, PaginationProps, pagination, pagination_items,
        },
        popover::{
            Popover, PopoverDescription, PopoverDescriptionElement, PopoverDescriptionProps,
            PopoverElement, PopoverEvent, PopoverHeader, PopoverHeaderElement, PopoverHeaderProps,
            PopoverProps, PopoverTitle, PopoverTitleElement, PopoverTitleProps, popover,
            popover_description, popover_header, popover_title,
        },
        progress::{Progress, ProgressElement, ProgressProps, progress},
        radio_group::{
            RadioGroup, RadioGroupElement, RadioGroupEvent, RadioGroupItem, RadioGroupItemElement,
            RadioGroupItemProps, RadioGroupProps, radio_group, radio_group_item,
        },
        select::{
            Select, SelectApi, SelectElement, SelectEntry, SelectEvent, SelectItem, SelectProps,
            SelectValue, select,
        },
        selection_bar::{
            SelectionBar, SelectionBarAction, SelectionBarActionElement, SelectionBarActionEvent,
            SelectionBarActionProps, SelectionBarActionVariant, SelectionBarElement,
            SelectionBarEvent, SelectionBarPlacement, SelectionBarProps, SelectionBarSeparator,
            SelectionBarSeparatorElement, SelectionBarSeparatorProps, selection_bar,
            selection_bar_action, selection_bar_separator,
        },
        separator::{Separator, SeparatorElement, SeparatorProps, separator},
        sheet::{
            Sheet, SheetClose, SheetCloseElement, SheetContent, SheetContentElement,
            SheetContentProps, SheetDescription, SheetDescriptionElement, SheetDescriptionProps,
            SheetElement, SheetEvent, SheetFooter, SheetFooterElement, SheetFooterProps,
            SheetHeader, SheetHeaderElement, SheetHeaderProps, SheetProps, SheetTitle,
            SheetTitleElement, SheetTitleProps, sheet, sheet_close, sheet_content,
            sheet_description, sheet_footer, sheet_header, sheet_title,
        },
        shimmer::{Shimmer, ShimmerElement, ShimmerProps, shimmer},
        skeleton::{Skeleton, SkeletonElement, SkeletonProps, skeleton},
        slider::{
            Slider, SliderBubble, SliderElement, SliderEvent, SliderFormat, SliderMark,
            SliderProps, SliderScale, SliderValue, slider,
        },
        spinner::{Spinner, SpinnerElement, SpinnerProps, spinner},
        switch::{Switch, SwitchApi, SwitchElement, SwitchEvent, SwitchProps, switch},
        table::{
            Table, TableBody, TableBodyElement, TableBodyProps, TableCaption, TableCaptionElement,
            TableCaptionProps, TableCell, TableCellElement, TableCellProps, TableElement,
            TableFooter, TableFooterElement, TableHead, TableHeadElement, TableHeader,
            TableHeaderElement, TableHeaderProps, TableProps, TableRow, TableRowElement,
            TableRowProps, table, table_body, table_caption, table_cell, table_footer, table_head,
            table_header, table_row,
        },
        tabs::{
            Tabs, TabsClose, TabsCloseElement, TabsCloseProps, TabsContent, TabsContentElement,
            TabsContentProps, TabsElement, TabsEvent, TabsList, TabsListElement, TabsListProps,
            TabsProps, TabsTrigger, TabsTriggerElement, TabsTriggerEvent, TabsTriggerProps,
            TabsVariant, tabs, tabs_close, tabs_content, tabs_list, tabs_trigger,
        },
        textarea::{
            Textarea, TextareaApi, TextareaElement, TextareaEvent, TextareaProps, textarea,
        },
        toast::{
            ToastAnswer, ToastAnswerFuture, ToastAutoClose, ToastBuilder, ToastButton,
            ToastDismiss, ToastIcon, ToastKind, ToastOffset, ToastOptions, ToastPlacement,
            ToastResult, Toaster, ToasterElement, ToasterEvent, ToasterOutlet,
            ToasterOutletElement, ToasterOutletProps, ToasterProps, dismiss_toast, toast, toaster,
            toaster_outlet,
        },
        toggle::{Toggle, ToggleElement, ToggleEvent, ToggleProps, ToggleVariant, toggle},
        toggle_group::{
            ToggleGroup, ToggleGroupElement, ToggleGroupEvent, ToggleGroupItem,
            ToggleGroupItemElement, ToggleGroupItemProps, ToggleGroupProps, toggle_group,
            toggle_group_item,
        },
        tooltip::{Tooltip, TooltipElement, TooltipEvent, TooltipProps, tooltip},
    },
    foundation::{
        FieldRef, Icon, IconElement, IconName, IconProps, PointerType, PressEvent, Size, icon,
        labels::{self, set_translator},
    },
    theme::{
        ScopeTokens, Theme, ThemeAppearance, ThemeScope, ThemeScopeElement, ThemeScopeProps,
        provide_theme_scope, provide_theme_scope_with, theme, theme_scope,
    },
};

/// The library's UI set: what TSX imports from `nsh-longbridge`, one part
/// per file that defines components or modules, named after the file
/// (`docs/conventions.md`). A web app's runtime links only the parts the
/// app imports, and loads those of code it imports later with that code.
#[native_module("nsh-longbridge")]
mod native {
    use super::*;

    /// `Alert` and its parts.
    pub fn alert(registry: &mut Registry) {
        registry
            .register::<Alert>()
            .register::<AlertAction>()
            .register::<AlertDescription>()
            .register::<AlertTitle>();
    }

    /// `AlertDialog` and its parts.
    pub fn alert_dialog(registry: &mut Registry) {
        registry
            .register::<AlertDialog>()
            .register::<AlertDialogAction>()
            .register::<AlertDialogCancel>()
            .register::<AlertDialogContent>()
            .register::<AlertDialogDescription>()
            .register::<AlertDialogFooter>()
            .register::<AlertDialogHeader>()
            .register::<AlertDialogMedia>()
            .register::<AlertDialogTitle>();
    }

    /// `Avatar` and its parts.
    pub fn avatar(registry: &mut Registry) {
        registry
            .register::<Avatar>()
            .register::<AvatarBadge>()
            .register::<AvatarGroup>()
            .register::<AvatarGroupCount>();
    }

    /// `Badge`.
    pub fn badge(registry: &mut Registry) {
        registry.register::<Badge>();
    }

    /// `Button`.
    pub fn button(registry: &mut Registry) {
        registry.register::<Button>();
    }

    /// `Calendar`.
    pub fn calendar(registry: &mut Registry) {
        registry.register::<Calendar>();
    }

    /// `Card` and its parts.
    pub fn card(registry: &mut Registry) {
        registry
            .register::<Card>()
            .register::<CardAction>()
            .register::<CardContent>()
            .register::<CardDescription>()
            .register::<CardFooter>()
            .register::<CardHeader>()
            .register::<CardTitle>();
    }

    /// `Checkbox`.
    pub fn checkbox(registry: &mut Registry) {
        registry.register::<Checkbox>();
    }

    /// `DataTable`.
    pub fn data_table(registry: &mut Registry) {
        registry.register::<DataTable>();
    }

    /// `DatePicker`.
    pub fn date_picker(registry: &mut Registry) {
        registry.register::<DatePicker>();
    }

    /// `Combobox`.
    pub fn combobox(registry: &mut Registry) {
        registry.register::<Combobox>();
    }

    /// `Command` and `CommandDialog`.
    pub fn command(registry: &mut Registry) {
        registry.register::<Command>().register::<CommandDialog>();
    }

    /// `ContextMenu`.
    pub fn context_menu(registry: &mut Registry) {
        registry.register::<ContextMenu>();
    }

    /// `Dialog` and its parts.
    pub fn dialog(registry: &mut Registry) {
        registry
            .register::<Dialog>()
            .register::<DialogClose>()
            .register::<DialogContent>()
            .register::<DialogDescription>()
            .register::<DialogFooter>()
            .register::<DialogHeader>()
            .register::<DialogTitle>();
    }

    /// `DropdownMenu` and its parts.
    pub fn dropdown_menu(registry: &mut Registry) {
        registry
            .register::<DropdownMenu>()
            .register::<DropdownMenuCheckboxItem>()
            .register::<DropdownMenuGroup>()
            .register::<DropdownMenuItem>()
            .register::<DropdownMenuLabel>()
            .register::<DropdownMenuRadioGroup>()
            .register::<DropdownMenuRadioItem>()
            .register::<DropdownMenuSeparator>()
            .register::<DropdownMenuShortcut>()
            .register::<DropdownMenuSub>()
            .register::<DropdownMenuSubTrigger>();
    }

    /// `Field` and its parts.
    pub fn field(registry: &mut Registry) {
        registry
            .register::<Field>()
            .register::<FieldContent>()
            .register::<FieldDescription>()
            .register::<FieldError>()
            .register::<FieldGroup>()
            .register::<FieldLabel>()
            .register::<FieldLegend>()
            .register::<FieldSeparator>()
            .register::<FieldSet>()
            .register::<FieldTitle>();
    }

    /// `Icon`.
    pub fn icon(registry: &mut Registry) {
        registry.register::<Icon>();
    }

    /// `Input`.
    pub fn input(registry: &mut Registry) {
        registry.register::<Input>();
    }

    /// `InputGroup` and its parts.
    pub fn input_group(registry: &mut Registry) {
        registry
            .register::<InputGroup>()
            .register::<InputGroupAddon>()
            .register::<InputGroupButton>()
            .register::<InputGroupPasswordToggle>();
    }

    /// `Kbd` and `KbdGroup`.
    pub fn kbd(registry: &mut Registry) {
        registry.register::<Kbd>().register::<KbdGroup>();
    }

    /// `Label`.
    pub fn label(registry: &mut Registry) {
        registry.register::<Label>();
    }

    /// `Pagination`.
    pub fn pagination(registry: &mut Registry) {
        registry.register::<Pagination>();
    }

    /// `Popover` and its parts.
    pub fn popover(registry: &mut Registry) {
        registry
            .register::<Popover>()
            .register::<PopoverDescription>()
            .register::<PopoverHeader>()
            .register::<PopoverTitle>();
    }

    /// `Progress`.
    pub fn progress(registry: &mut Registry) {
        registry.register::<Progress>();
    }

    /// `RadioGroup` and `RadioGroupItem`.
    pub fn radio_group(registry: &mut Registry) {
        registry
            .register::<RadioGroup>()
            .register::<RadioGroupItem>();
    }

    /// `Select`.
    pub fn select(registry: &mut Registry) {
        registry.register::<Select>();
    }

    /// `SelectionBar` and its parts.
    pub fn selection_bar(registry: &mut Registry) {
        registry
            .register::<SelectionBar>()
            .register::<SelectionBarAction>()
            .register::<SelectionBarSeparator>();
    }

    /// `Separator`.
    pub fn separator(registry: &mut Registry) {
        registry.register::<Separator>();
    }

    /// `Sheet` and its parts.
    pub fn sheet(registry: &mut Registry) {
        registry
            .register::<Sheet>()
            .register::<SheetClose>()
            .register::<SheetContent>()
            .register::<SheetDescription>()
            .register::<SheetFooter>()
            .register::<SheetHeader>()
            .register::<SheetTitle>();
    }

    /// `Shimmer`.
    pub fn shimmer(registry: &mut Registry) {
        registry.register::<Shimmer>();
    }

    /// `Skeleton`.
    pub fn skeleton(registry: &mut Registry) {
        registry.register::<Skeleton>();
    }

    /// `Slider`.
    pub fn slider(registry: &mut Registry) {
        registry.register::<Slider>();
    }

    /// `Spinner`.
    pub fn spinner(registry: &mut Registry) {
        registry.register::<Spinner>();
    }

    /// `Switch`.
    pub fn switch(registry: &mut Registry) {
        registry.register::<Switch>();
    }

    /// `Table` and its parts.
    pub fn table(registry: &mut Registry) {
        registry
            .register::<Table>()
            .register::<TableBody>()
            .register::<TableCaption>()
            .register::<TableCell>()
            .register::<TableFooter>()
            .register::<TableHead>()
            .register::<TableHeader>()
            .register::<TableRow>();
    }

    /// `Tabs` and its parts.
    pub fn tabs(registry: &mut Registry) {
        registry
            .register::<Tabs>()
            .register::<TabsClose>()
            .register::<TabsContent>()
            .register::<TabsList>()
            .register::<TabsTrigger>();
    }

    /// `Textarea`.
    pub fn textarea(registry: &mut Registry) {
        registry.register::<Textarea>();
    }

    /// `ThemeScope` (`theme/scope.rs`).
    pub fn scope(registry: &mut Registry) {
        registry.register::<ThemeScope>();
    }

    /// `Toggle`.
    pub fn toggle(registry: &mut Registry) {
        registry.register::<Toggle>();
    }

    /// `ToggleGroup` and `ToggleGroupItem`.
    pub fn toggle_group(registry: &mut Registry) {
        registry
            .register::<ToggleGroup>()
            .register::<ToggleGroupItem>();
    }

    /// `Tooltip`.
    pub fn tooltip(registry: &mut Registry) {
        registry.register::<Tooltip>();
    }

    /// `Toaster`, `ToasterOutlet` and the `Toasts` module.
    pub fn toast(registry: &mut Registry) {
        registry
            .register::<Toaster>()
            .register::<ToasterOutlet>()
            .module::<crate::components::toast::Toasts>();
    }

    /// The `Labels` module: the components' built-in strings.
    pub fn labels(registry: &mut Registry) {
        registry.module::<crate::foundation::labels::Labels>();
    }
}
