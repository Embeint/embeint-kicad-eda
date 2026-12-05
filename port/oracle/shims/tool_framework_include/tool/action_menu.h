// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
// FOREIGN BASE FIXTURE, not ACTION_MENU or its constructor. The owned zoom header
// needs only this virtual interface. Its GUI base is never claimed as qualified.
#include <tool/tool_event.h>
#include <wx/event.h>
#include <cstddef>
class ACTION_MENU
{
public:
    virtual ~ACTION_MENU() = default;
    virtual void UpdateTitle() = 0;
    static void* operator new( std::size_t aSize );
    static void  operator delete( void* aPointer ) noexcept;

private:
    virtual ACTION_MENU*   create() const = 0;
    virtual OPT_TOOL_EVENT eventHandler( const wxMenuEvent& ) = 0;
    virtual void           update() = 0;
};
